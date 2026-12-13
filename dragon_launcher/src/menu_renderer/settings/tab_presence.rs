use std::sync::Mutex;

use iced::{
    Length,
    widget::{self, column, row},
};

use crate::{
    config::{
        LauncherConfig,
        discord_rpc::{PresenceStatusDisplayType, RpcConfig, RpcText},
    },
    icons,
    menu_renderer::{Column, FONT_MONO, button_with_icon, checkered_list, tr, tsubtitle},
    message_update::PresenceConnectionState,
    state::{MenuLauncherSettings, Message, RpcInnerMessage, RpcMessage},
    stylesheet::{styles::LauncherTheme, widgets::StyleButton},
};

impl MenuLauncherSettings {
    pub(super) fn view_presence_tab<'a>(
        &'a self,
        config: &'a LauncherConfig,
        discord_connection_state: &Mutex<PresenceConnectionState>,
    ) -> Column<'a> {
        let lang = config.c_language();
        let rpc_config = config.discord_rpc.clone().unwrap_or_default();
        let presence_state = discord_connection_state
            .lock()
            .unwrap_or_else(|e| e.into_inner());

        let status = |icon, text: &'static str| {
            row![
                icon,
                widget::Space::with_width(5),
                widget::text(text)
                    .size(13)
                    .style(tsubtitle)
                    .shaping(widget::text::Shaping::Advanced)
            ]
        };

        let mut cards: Vec<Column<'a>> = vec![
            column![
                row![
                    widget::text(tr(lang, "Discord Rich Presence", "حالة Discord (Rich Presence)"))
                        .size(20)
                        .width(Length::Fill)
                        .shaping(widget::text::Shaping::Advanced),
                    button_with_icon(
                        icons::refresh_s(14),
                        tr(lang, "Reset to Defaults", "إعادة للافتراضي"),
                        14,
                    )
                    .on_press_with(|| RpcMessage::ResetPresence.into()),
                ]
            ],
            column![
                widget::checkbox(
                    tr(lang, "Enable Broadcast", "تفعيل عرض النشاط"),
                    rpc_config.enable
                )
                .text_shaping(widget::text::Shaping::Advanced)
                .on_toggle(|n| RpcMessage::Toggle(n).into()),
                widget::text(tr(
                    lang,
                    "Sometimes toggling this option might take some time to apply the activity updates on Discord.",
                    "قد يستغرق تبديل هذا الخيار بضع ثوانٍ حتى يظهر التحديث في Discord.",
                ))
                .size(12)
                .style(tsubtitle)
                .shaping(widget::text::Shaping::Advanced),
                widget::Space::with_height(5),
                match *presence_state {
                    PresenceConnectionState::Uninitialized => {
                        if rpc_config.enable {
                            status(
                                icons::clock_s(13),
                                tr(lang, "Waiting for Discord...", "بانتظار Discord..."),
                            )
                        } else {
                            status(
                                icons::cross_s(13),
                                tr(lang, "Not enabled.", "غير مفعّل."),
                            )
                        }
                    }
                    PresenceConnectionState::Connected => status(
                        icons::clock_s(13),
                        tr(lang, "Waiting for activity...", "بانتظار النشاط..."),
                    ),
                    PresenceConnectionState::Active => status(
                        icons::version_tick_s(13),
                        tr(lang, "Synced!", "متصل ومزامَن!"),
                    ),
                    PresenceConnectionState::Disconnected => status(
                        icons::clock_s(13),
                        tr(
                            lang,
                            "Disconnected, waiting for Discord...",
                            "انقطع الاتصال، بانتظار Discord...",
                        ),
                    ),
                },
            ]
            .spacing(5),
            column![
                widget::text(tr(lang, "Core Settings:", "الإعدادات الأساسية:"))
                    .shaping(widget::text::Shaping::Advanced),
                widget::text(tr(
                    lang,
                    "Tweak initial/custom presence, add flavor, change names, let your imagination fly.",
                    "خصّص نص النشاط الذي يظهر في حسابك على Discord.",
                ))
                .size(12)
                .style(tsubtitle)
                .shaping(widget::text::Shaping::Advanced),
                widget::Space::with_height(6),
                column![
                    rpc_config.basic.view(
                        if rpc_config.update_on_game_open {
                            tr(lang, "Startup Presence", "نشاط البداية")
                        } else {
                            tr(lang, "Custom Presence", "نشاط مخصص")
                        },
                        RpcMessage::DefaultChanged,
                    ),
                    if rpc_config.enable {
                        column![
                            button_with_icon(
                                icons::discord_s(16),
                                tr(lang, "Set Now", "تطبيق الآن"),
                                12,
                            )
                            .padding([5, 10])
                            .on_press(RpcMessage::SetPresenceNow.into()),
                            widget::text(tr(
                                lang,
                                "Changes will take effect on launcher restart or with the press of the button above.",
                                "تُطبَّق التغييرات عند إعادة تشغيل اللانشر أو بالضغط على الزر أعلاه.",
                            ))
                            .size(12)
                            .style(tsubtitle)
                            .shaping(widget::text::Shaping::Advanced),
                        ]
                        .spacing(5)
                    } else {
                        column![
                            widget::text(tr(
                                lang,
                                "Toggle 'Enable Broadcast' to actually start using presences.",
                                "فعّل «تفعيل عرض النشاط» لبدء استخدام حالة Discord.",
                            ))
                            .size(12)
                            .style(tsubtitle)
                            .shaping(widget::text::Shaping::Advanced),
                        ]
                    },
                ]
                .spacing(20),
            ]
            .spacing(5),
            column![
                widget::text(tr(lang, "Toggles:", "خيارات إضافية:"))
                    .shaping(widget::text::Shaping::Advanced),
                widget::Space::with_height(5),
                widget::checkbox(
                    tr(
                        lang,
                        "Change presence during play/quit events",
                        "تغيير الحالة تلقائيًا عند تشغيل/إغلاق اللعبة",
                    ),
                    rpc_config.update_on_game_open,
                )
                .text_shaping(widget::text::Shaping::Advanced)
                .on_toggle(|n| RpcMessage::TogglePresenceOnGameEvent(n).into()),
                widget::text(tr(
                    lang,
                    "Disabling this will ensure that only the custom rich presence set above stays alive when you run the launcher and/or play Minecraft.",
                    "عند إيقافه يبقى النشاط المخصص أعلاه ثابتًا أثناء استخدام اللانشر واللعب.",
                ))
                .size(12)
                .style(tsubtitle)
                .shaping(widget::text::Shaping::Advanced),
                widget::Space::with_height(5),
                row![
                    widget::checkbox(
                        tr(lang, "Competing Mode", "وضع المنافسة"),
                        rpc_config.competing
                    )
                    .text_shaping(widget::text::Shaping::Advanced)
                    .on_toggle(|n| RpcMessage::ToggleCompeting(n).into()),
                    widget::Space::with_width(5),
                    icons::paintbrush_s(15),
                ],
                widget::text(tr(
                    lang,
                    "A fancier way to show off your activities.",
                    "طريقة مميزة لعرض نشاطك على Discord.",
                ))
                .size(12)
                .style(tsubtitle)
                .shaping(widget::text::Shaping::Advanced),
            ]
            .spacing(5),
        ];

        if rpc_config.update_on_game_open {
            cards.push(
                column![
                    widget::text(tr(lang, "Event Presences:", "حالات الأحداث:"))
                        .shaping(widget::text::Shaping::Advanced),
                    widget::text(tr(
                        lang,
                        "NOTE: You can use substitutes like ${instance} and ${version} for instance and version names respectively.",
                        "ملاحظة: يمكنك استخدام ${instance} و${version} لإدراج اسم النسخة والإصدار تلقائيًا.",
                    ))
                    .size(12)
                    .style(tsubtitle)
                    .shaping(widget::text::Shaping::Advanced),
                    widget::Space::with_height(6),
                    row![
                        rpc_config
                            .on_gameopen
                            .view(tr(lang, "Game Launch", "عند التشغيل"), RpcMessage::GameOpen),
                        widget::Space::with_height(3),
                        rpc_config
                            .on_gameexit
                            .view(tr(lang, "Game Exit", "عند الإغلاق"), RpcMessage::GameExit),
                    ]
                    .spacing(10)
                ]
                .spacing(5),
            );
        }

        cards.push(
            column![
                widget::text(tr(lang, "App/Activity Name", "اسم التطبيق/النشاط"))
                    .shaping(widget::text::Shaping::Advanced),
                widget::text(tr(
                    lang,
                    "Replace the default 'DragonLauncher' name with something else:",
                    "استبدل الاسم الافتراضي «DragonLauncher» باسم آخر:",
                ))
                .size(12)
                .style(tsubtitle)
                .shaping(widget::text::Shaping::Advanced),
                widget::Space::with_height(2),
                widget::text_input(
                    "(e.g. epic game)",
                    rpc_config.name.as_deref().unwrap_or_default()
                )
                .size(21)
                .on_input(|v| RpcMessage::SetName(v).into()),
                widget::Space::with_height(10),
                widget::text(tr(lang, "Status Display Type", "نوع عرض الحالة"))
                    .shaping(widget::text::Shaping::Advanced),
                widget::text(tr(
                    lang,
                    "Choose which one to display in your profile banner as status:",
                    "اختر ما يظهر في شريط الحالة بملفك الشخصي:",
                ))
                .size(12)
                .style(tsubtitle)
                .shaping(widget::text::Shaping::Advanced),
                widget::Space::with_height(5),
                get_sdt_selector(&rpc_config)
            ]
            .spacing(5),
        );

        checkered_list(cards)
    }
}

impl RpcText {
    fn view<'a>(
        &self,
        label: &str,
        m: impl Fn(RpcInnerMessage) -> RpcMessage + 'a + Clone,
    ) -> Column<'a> {
        let m1 = m.clone();
        let m2 = m.clone();
        let m3 = m.clone();

        let space = |e| row![widget::Space::with_width(10), e];

        let top_text = self.top_text.as_deref().unwrap_or_default();
        let bottom_text = self.bottom_text.as_deref().unwrap_or_default();

        column![
            widget::text(format!(
                "{label} {}",
                if self.top_text.is_none() && self.bottom_text.is_none() {
                    "(Disabled)"
                } else {
                    ""
                }
            )),
            widget::text_input("Top Text", top_text)
                .size(14)
                .on_input(move |v| m1(RpcInnerMessage::TopText(v)).into()),
        ]
        .push_maybe((!top_text.is_empty()).then(|| {
            space(
                widget::text_input(
                    "Top Text URL (optional)",
                    self.top_text_url.as_deref().unwrap_or_default(),
                )
                .size(14)
                .font(FONT_MONO)
                .on_input(move |v| m2(RpcInnerMessage::TopTextURL(v)).into()),
            )
        }))
        .push(
            widget::text_input("Bottom Text", bottom_text)
                .size(14)
                .on_input(move |v| m(RpcInnerMessage::BottomText(v)).into()),
        )
        .push_maybe((!bottom_text.is_empty()).then(|| {
            space(
                widget::text_input(
                    "Bottom Text URL (optional)",
                    self.bottom_text_url.as_deref().unwrap_or_default(),
                )
                .size(14)
                .font(FONT_MONO)
                .on_input(move |v| m3(RpcInnerMessage::BottomTextURL(v)).into()),
            )
        }))
        .spacing(5)
    }
}

pub fn get_sdt_selector(config: &RpcConfig) -> widget::Row<'static, Message, LauncherTheme> {
    const PADDING: iced::Padding = iced::Padding {
        top: 5.0,
        bottom: 5.0,
        right: 10.0,
        left: 10.0,
    };

    let s_dt = config.status_display_type;

    widget::row(PresenceStatusDisplayType::ALL.iter().map(|dt| {
        if *dt == s_dt {
            // Selected item
            widget::container(row![
                icons::checkmark_s(15),
                widget::Space::with_width(5),
                widget::text(dt.to_string()).size(14)
            ])
            .padding(PADDING)
            .into()
        } else {
            // Unselected item (click to select)
            widget::button(widget::text(dt.to_string()).size(14))
                .padding(PADDING)
                .style(|theme: &LauncherTheme, s| {
                    LauncherTheme {
                        alpha: 1.0,
                        ..*theme
                    }
                    .style_button(s, StyleButton::Round)
                })
                .on_press(RpcMessage::StatusDisplayTypePicked(*dt).into())
                .into()
        }
    }))
    .spacing(5)
}
