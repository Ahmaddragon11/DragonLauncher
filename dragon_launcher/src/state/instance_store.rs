use std::{
    collections::HashMap,
    sync::mpsc::Sender,
    time::{Duration, Instant},
};

use iced::{Task, futures::executor::block_on};
use ql_core::{Instance, InstanceKind, LaunchedProcess, OS_NAME, err, read_log::LogLine};

use crate::state::{FsWatcher, GameProcess, InstanceLog, LogState, Message, State, get_entries};

/// Best-effort non-blocking write to a child process's stdin: polls the
/// write once with a noop waker instead of blocking the UI thread.
/// Returns `Err(WouldBlock)` when the pipe is not immediately writable.
fn try_write_stdin(
    stdin: &mut tokio::process::ChildStdin,
    bytes: &[u8],
) -> std::io::Result<usize> {
    use std::task::{Context, Poll};
    use tokio::io::AsyncWrite;
    let waker = std::task::Waker::noop();
    let mut cx = Context::from_waker(waker);
    match std::pin::Pin::new(stdin).poll_write(&mut cx, bytes) {
        Poll::Ready(res) => res,
        Poll::Pending => Err(std::io::Error::new(
            std::io::ErrorKind::WouldBlock,
            "child stdin would block",
        )),
    }
}

#[derive(Default)]
pub struct InstanceStore {
    client_list: Option<Vec<String>>,
    server_list: Option<Vec<String>>,
    client_watcher: Option<FsWatcher>,
    server_watcher: Option<FsWatcher>,
    /// When a directory-scan reload was last spawned, per kind.
    /// While a reload is pending, further watcher events are left
    /// queued (`peek_changed`, no drain) instead of spawning
    /// overlapping scans every tick during file-activity bursts.
    /// Cleared by `list_loaded`; the 30s expiry in `tick` covers
    /// the error path, which never reaches `list_loaded`.
    client_reload_pending_since: Option<Instant>,
    server_reload_pending_since: Option<Instant>,

    processes: HashMap<Instance, GameProcess>,
    logs: HashMap<Instance, InstanceLog>,
}

impl InstanceStore {
    pub fn tick(
        &mut self,
        tasks: &mut Vec<Task<Message>>,
        state: &mut State,
        selected_instance: Option<&Instance>,
    ) {
        // Coalesce watcher-triggered rescans: at most one in flight
        // per kind. Previously every tick with queued events (e.g.
        // while a modpack is being extracted) spawned another scan,
        // and out-of-order completions could resurrect stale lists.
        const RELOAD_PENDING_TIMEOUT: Duration = Duration::from_secs(30);
        let client_pending = self
            .client_reload_pending_since
            .is_some_and(|t| t.elapsed() < RELOAD_PENDING_TIMEOUT);
        if !client_pending
            && self
                .client_watcher
                .as_ref()
                .is_some_and(FsWatcher::peek_changed)
        {
            // Drain now so `peek_changed` reflects only new events.
            _ = self.client_watcher.as_ref().map(FsWatcher::has_changed);
            self.client_reload_pending_since = Some(Instant::now());
            tasks.push(Task::perform(
                get_entries(InstanceKind::Client),
                Message::CoreListLoaded,
            ));
        }
        let server_pending = self
            .server_reload_pending_since
            .is_some_and(|t| t.elapsed() < RELOAD_PENDING_TIMEOUT);
        if !server_pending
            && self
                .server_watcher
                .as_ref()
                .is_some_and(FsWatcher::peek_changed)
        {
            _ = self.server_watcher.as_ref().map(FsWatcher::has_changed);
            self.server_reload_pending_since = Some(Instant::now());
            tasks.push(Task::perform(
                get_entries(InstanceKind::Server),
                Message::CoreListLoaded,
            ));
        }

        for (instance, process) in &mut self.processes {
            let log_state = if let State::Launch(menu) = state {
                &mut menu.log_state
            } else {
                &mut None
            };
            Self::read_game_logs(
                process,
                instance,
                &mut self.logs,
                log_state,
                selected_instance,
            );
        }
    }

    pub fn safe_to_quit(&self) -> bool {
        self.processes.is_empty()
    }

    pub fn server_cmd_edit(&mut self, server: &Instance, c: String) {
        if let Some(log) = self.logs.get_mut(server) {
            log.command = c;
        }
    }

    pub fn server_cmd_submit(&mut self, server: &Instance) {
        if let Some(log) = self.logs.get_mut(server)
            && let Some(p) = self.processes.get_mut(server)
            && let Some((stdin, _)) = &mut p.server_input
        {
            let command = format!("{}\n", log.command);
            // Non-blocking write: `block_on(write_all)` here ran on
            // the UI thread and could freeze the whole window if
            // the server's stdin pipe was full. On failure the
            // command stays in the input box for a retry instead.
            match try_write_stdin(stdin, command.as_bytes()) {
                Ok(n) if n == command.len() => {
                    // Make the input command visible in the log
                    log.log.push(format!("> {}", log.command));
                    log.command.clear();
                }
                Ok(n) => {
                    err!(
                        "Server command partially written ({n}/{} bytes)",
                        command.len()
                    );
                }
                Err(err) => {
                    err!("Could not send server command: {err}");
                }
            }
        }
    }

    fn read_game_logs(
        process: &GameProcess,
        instance: &Instance,
        logs: &mut HashMap<Instance, InstanceLog>,
        log_state: &mut Option<LogState>,
        selected_instance: Option<&Instance>,
    ) {
        let update_ui = selected_instance.is_some_and(|n| n == instance);
        let Some(receiver) = process.receiver.as_ref() else {
            return;
        };
        let Some(first) = receiver.try_recv().ok() else {
            return;
        };

        // One `instance.clone()` for the map entry per tick-with-data,
        // instead of one per log line (game log floods = many lines
        // per tick). Lines are also batched into a single text-editor
        // paste below instead of a Move+Paste per line.
        let log = logs.entry(instance.clone()).or_insert_with(|| {
            let log_start = format!(
                "[00:00:00] [launcher/INFO] {} (OS: {OS_NAME})\n",
                if instance.is_server() {
                    "Starting Minecraft server"
                } else {
                    "Launching Minecraft"
                },
            );

            if update_ui {
                *log_state = Some(LogState {
                    content: iced::widget::text_editor::Content::with_text(&log_start),
                });
            }
            InstanceLog {
                log: vec![log_start],
                has_crashed: false,
                command: String::new(),
            }
        });

        let mut ui_batch = String::new();
        let mut push_line = |message: LogLine, log: &mut InstanceLog, ui_batch: &mut String| {
            let message = message.to_string();
            if update_ui {
                ui_batch.push_str(&message);
            }
            log.log.push(message);
        };
        push_line(first, log, &mut ui_batch);
        while let Ok(message) = receiver.try_recv() {
            push_line(message, log, &mut ui_batch);
        }

        // Bound the stored log (long sessions otherwise grow it
        // without limit, and every copy/upload joins all of it).
        // Keep the tail: crash diagnostics live at the end.
        const MAX_LOG_LINES: usize = 8192;
        const TRIM_TO_LINES: usize = 4096;
        let trimmed = if log.log.len() > MAX_LOG_LINES {
            log.log.drain(..log.log.len() - TRIM_TO_LINES);
            true
        } else {
            false
        };

        if update_ui && let Some(state) = log_state {
            use iced::widget::text_editor::{Action, Edit, Motion};
            let content = &mut state.content;
            if trimmed {
                // Editor content is unbounded too; rebuild it from
                // the trimmed buffer (same join `load_logs` uses)
                // instead of letting it grow forever. Amortized:
                // runs at most once per ~4096 new lines.
                *content = iced::widget::text_editor::Content::with_text(&log.log.join("\n"));
            } else if !ui_batch.is_empty() {
                content.perform(Action::Move(Motion::DocumentEnd));
                content.perform(Action::Edit(Edit::Paste(std::sync::Arc::new(ui_batch))));
            }
        }
    }

    pub fn list_loaded(&mut self, list: Vec<String>, kind: InstanceKind) {
        // A reload just completed; allow the next watcher event to
        // spawn a fresh scan (see `tick`).
        match kind {
            InstanceKind::Client => self.client_reload_pending_since = None,
            InstanceKind::Server => self.server_reload_pending_since = None,
        }
        let (self_list, self_watcher) = match kind {
            InstanceKind::Client => (&mut self.client_list, &mut self.client_watcher),
            InstanceKind::Server => (&mut self.server_list, &mut self.server_watcher),
        };
        *self_list = Some(list);

        if self_watcher.is_none() {
            let dir = kind.get_root_directory();
            let watcher = match FsWatcher::new(dir) {
                Ok(n) => n,
                Err(err) => {
                    err!("Couldn't start dir watcher! {err}");
                    return;
                }
            };
            *self_watcher = Some(watcher);
        }
    }

    pub fn list_get(&self, kind: InstanceKind) -> Option<&[String]> {
        match kind {
            InstanceKind::Client => self.client_list.as_deref(),
            InstanceKind::Server => self.server_list.as_deref(),
        }
    }

    pub fn list_has_no_instances(&self) -> bool {
        match (
            self.list_get(InstanceKind::Client),
            self.list_get(InstanceKind::Server),
        ) {
            (None, None) => false,
            (Some(n), None) | (None, Some(n)) => n.is_empty(),
            (Some(n1), Some(n2)) => n1.is_empty() && n2.is_empty(),
        }
    }

    pub fn is_running(&self, instance: &Instance) -> bool {
        self.processes.contains_key(instance)
    }

    pub fn logs_get(&self, instance: &Instance) -> Option<&InstanceLog> {
        self.logs.get(instance)
    }

    pub fn logs_clear(&mut self, instance: &Instance) {
        self.logs.remove(instance);
    }

    pub fn logs_set_crashed(&mut self, instance: &Instance) {
        if let Some(log) = self.logs.get_mut(instance) {
            log.has_crashed = true;
        }
    }

    pub fn instance_launched(&mut self, child: LaunchedProcess) -> Sender<LogLine> {
        let (sender, receiver) = std::sync::mpsc::channel();
        let server_input = block_on(child.child.lock())
            .stdin
            .take()
            .map(|n| (n, false));
        self.processes.insert(
            child.instance.clone(),
            GameProcess {
                child,
                receiver: Some(receiver),
                server_input,
            },
        );
        sender
    }

    pub fn terminate_instance(&mut self, instance: Instance) -> Task<Message> {
        // The kill/stop operations below used to `block_on` the
        // child's async mutex / stdin write on the UI thread, which
        // could freeze the window while the lock or pipe was busy.
        // They now run on a spawned task / non-blocking write.
        match instance.kind {
            InstanceKind::Client => {
                if let Some(process) = self.processes.remove(&instance) {
                    let child = process.child.child;
                    tokio::spawn(async move {
                        let mut child = child.lock().await;
                        _ = child.start_kill();
                    });
                }
            }
            InstanceKind::Server => {
                if let Some(GameProcess {
                    server_input: Some((stdin, has_issued_stop_command)),
                    child,
                    ..
                }) = self.processes.get_mut(&instance)
                {
                    *has_issued_stop_command = true;
                    if child.is_classic_server {
                        let child = child.child.clone();
                        tokio::spawn(async move {
                            let mut child = child.lock().await;
                            _ = child.start_kill();
                        });
                    } else if try_write_stdin(stdin, b"stop\n").is_err() {
                        // Couldn't deliver "stop" without blocking
                        // (pipe full / broken): fall back to a kill,
                        // which is what terminating means anyway.
                        let child = child.child.clone();
                        tokio::spawn(async move {
                            let mut child = child.lock().await;
                            _ = child.start_kill();
                        });
                    }
                }
            }
        }
        Task::none()
    }

    pub fn instance_voluntarily_exited(
        &mut self,
        instance: &Instance,
        log_state: &mut Option<LogState>,
        selected_instance: Option<&Instance>,
    ) {
        if let Some(process) = self.processes.remove(instance) {
            Self::read_game_logs(
                &process,
                instance,
                &mut self.logs,
                log_state,
                selected_instance,
            );
        }
    }
}
