/* ==========================================================================
   DragonLauncher — Interactive Website Engine
   Zero-dependency ES6: Aurora Canvas, Interactive Launcher Simulator,
   Live Java 21 JVM Lab, Command Palette (Ctrl+K), Lightbox, OS Detection & i18n
   ========================================================================== */
(() => {
  'use strict';

  const html = document.documentElement;
  const reducedMotion = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
  const isAr = () => html.lang === 'ar';

  /* -------------------- Toast Feedback -------------------- */
  let toastTimer = null;
  function showToast(msg) {
    const el = document.getElementById('toast');
    if (!el) return;
    el.textContent = msg;
    el.classList.add('show');
    clearTimeout(toastTimer);
    toastTimer = setTimeout(() => el.classList.remove('show'), 2400);
  }

  function copyText(text, successEn, successAr) {
    const done = () => showToast(isAr() ? successAr : successEn);
    if (navigator.clipboard && navigator.clipboard.writeText) {
      navigator.clipboard.writeText(text).then(done, done);
    } else {
      done();
    }
  }

  /* -------------------- Complete EN / AR i18n Dictionary -------------------- */
  const EN = {};
  document.querySelectorAll('[data-i18n]').forEach((el) => {
    EN[el.getAttribute('data-i18n')] = el.textContent;
  });

  const AR = {
    nav_features: 'المميزات',
    nav_lab: 'مختبر الأداء',
    nav_gallery: 'معرض الصور',
    nav_download: 'التحميل',
    nav_faq: 'الأسئلة',
    cmd_btn: 'انتقال سريع',
    hero_eyebrow: 'الإصدار v0.5.3 · مبني 100% بلغة Rust',
    hero_h1_a: 'شغّل ماين كرافت بأقصى',
    hero_h1_b: 'سرعة أصلية.',
    hero_lead: 'لانشر أصلي خارق السرعة بلغة Rust لويندوز ولينكس وماك. نسخ معزولة، متجرا Modrinth وCurseForge مع التحميل بالخلفية، وإعدادات Java 21 G1GC جاهزة — بواجهة عربية كاملة (RTL).',
    hero_dl_win: 'حمّل لويندوز',
    hero_try_lab: 'جرّب مختبر الأداء',
    meta_free: 'مجاني ومفتوح المصدر GPL-3.0',
    meta_platforms: 'ويندوز · لينكس · ماك',
    meta_ci: 'بناء تلقائي عبر GitHub CI',
    sim_interactive: 'معاينة حيّة',
    sim_instances: 'النسخ',
    sim_account: 'الحساب',
    sim_ready: 'متصل',
    sim_tab_play: 'اللعب',
    sim_tab_store: 'متجر المودات',
    sim_tab_ram: 'الذاكرة',
    sim_tab_logs: 'السجلات',
    sim_caption: 'معاينة تفاعلية حقيقية — بدّل النسخ، جرّب التبويبات، ثبّت المودات أو اضغط تشغيل.',
    m_ram: 'استهلاك الذاكرة أثناء الخمول (Rust + Iced)',
    m_loaders: 'المشغّلات: Fabric وForge وNeoForge وQuilt وOptiFine',
    m_stores: 'متاجر مدمجة: Modrinth وCurseForge',
    m_rtl: 'واجهة عربية RTL وإنجليزية متكاملة',
    feat_kicker: 'الهندسة والحرفية',
    feat_title: 'مصمم لأعلى فريمات، بلا أي ثِقل.',
    feat_sub: 'بلا متصفح Electron ثقيل، بلا إعلانات، وبلا أخطاء صامتة — كل جزء مبني للسرعة والاستقرار والتحكم الفوري.',
    fc1_t: 'إقلاع فوري واستهلاك رام شبه معدوم',
    fc1_p: 'مجمّع مباشرة إلى كود أصلي مع LTO وتخزين مؤقت للأيقونات على كرت الشاشة. يترك DragonLauncher ذاكرة جهازك ومعالجك للعبة ماين كرافت بدل إهدار مئات الميجابايت على متصفح مدمج.',
    bench_electron: 'لانشرات Electron / WebView التقليدية',
    fc2_t: 'كل مشغّل وكل إصدار ماين كرافت بعزل نظيف',
    fc2_p: 'نظّم نسخك داخل مجلدات قابلة للسحب مع أيقونات مخصصة وسكنات وملاحظات Markdown ونسخ احتياطي للعوالم وتصفح ملفات .minecraft مباشرة — من Alpha حتى 1.21.x.',
    fc3_t: 'متجر مودات مزدوج مع تحميل في الخلفية',
    fc3_p: 'ابحث وثبّت المودات والحزم والشيدرز وحزم الموارد من Modrinth وCurseForge مع فلاتر الدقّة والفرز وشارة «مثبّت» وتنزيلات HTTP/2 مضغوطة تستمر أثناء تصفحك.',
    fc4_t: 'تحليل تلقائي للانهيارات ومشاركة mclo.gs بنقرة',
    fc4_p: 'عند حدوث تعارض مودات أو نفاد الذاكرة، يحلل DragonLauncher السجل تلقائيًا ويوضح لك السبب والحل بالعربية أو الإنجليزية مع زر رفع فوري إلى mclo.gs.',
    diag_hint: 'التشخيص: نفدت الذاكرة المخصصة للنسخة ← انتقل إلى تعديل الذاكرة وارفعها إلى 4 GB أو أكثر.',
    fc5_t: 'دعم عربي RTL من الدرجة الأولى',
    fc5_p: 'شرائط جانبية معكوسة، تشكيل حروف عربي سليم في الأزرار وخيارات التحديد، فرز مترجم في المتجر، وتجربة متكاملة في كل شاشة.',
    fc6_t: 'لوحة أوامر واختصارات للمحترفين',
    fc6_p: 'اضغط Ctrl+K في أي مكان للانتقال بين التبويبات أو تشغيل النسخ، وCtrl+1–6 للتبويبات، وCtrl+F للبحث، وCtrl+B لطي الشريط الجانبي.',
    fc7_t: 'شفاف ومحمول ومفتوح المصدر GPL-3.0',
    fc7_p: 'بلا تتبع، كتابة آمنة للإعدادات، دعم حسابات Microsoft وEly.by وLittleSkin والأوفلاين، وإصدارات مبنية تلقائيًا عبر GitHub Actions.',
    lab_kicker: 'مختبر JVM والفريمات التفاعلي',
    lab_title: 'اختر وضع الأداء. وعاين الأعلام الفعلية.',
    lab_sub: 'يفعّل DragonLauncher تلقائيًا خيارات G1GC التجريبية في Java 17/21/25 دون تعطل، ويمنع تعارض جامعي القمامة مع أعلامك الخاصة، ويطبّق تحسينات options.txt الآمنة لكل نسخة.',
    prof_default: 'افتراضي',
    prof_default_s: 'تشغيل فانيلا دون تعديل',
    prof_balanced: 'متوازن',
    prof_balanced_s: 'G1GC سلس · 12 تشنك',
    prof_perf: 'أداء عالٍ',
    prof_perf_s: 'Aikar G1GC · 10 تشنك',
    prof_ultra: 'أداء فائق',
    prof_ultra_s: 'توقف 50ms · AlwaysPreTouch',
    prof_extreme: 'أقصى أداء (Max FPS)',
    prof_extreme_s: 'تعديلات عميقة · إيقاف VSync',
    prof_lowend: 'أجهزة ضعيفة',
    prof_lowend_s: 'أقل ضغط على المعالج والرام',
    lab_ram_lbl: 'الذاكرة المخصصة للنسخة',
    g_pause: 'الحد المستهدف لتوقف GC',
    g_fps: 'تحسن ثبات الإطارات التقديري',
    g_render: 'مسافة العرض',
    copy: 'نسخ',
    gal_kicker: 'المعرض البصري',
    gal_title: 'واجهة صُممت لتمنحك التركيز الكامل.',
    gal_sub: 'اضغط أي لقطة لعرضها بالدقّة الكاملة. استخدم الأسهم للتنقل وEsc للإغلاق.',
    s1: 'مساحة النسخ والتشغيل السريع',
    s2: 'متجر Modrinth وCurseForge المدمج',
    s3: 'إدارة المودات والبروفايلات المحفوظة',
    s4: 'أكثر من 12 ثيمًا مع الوضع الداكن والفاتح',
    s5: 'سجلات حية مع تلميحات تحليل الأعطال',
    s6: 'واجهة أصلية خفيفة بلا تشتيت',
    dl_kicker: 'حمّل DragonLauncher',
    dl_title: 'جاهز خلال ثوانٍ. محمول بطبيعته.',
    dl_sub: 'لا تثبيت إجباري ولا خدمات خلفية مزعجة. حمّل الملف التنفيذي وابدأ اللعب فورًا.',
    os_detect: 'النظام المكتشف: جاهز للتحميل المباشر',
    dl_rec: 'موصى به',
    dl1_t: 'نسخة ويندوز المحمولة (EXE)',
    dl1_d: 'ملف تنفيذي مستقل — ضعه في أي مجلد وشغّله مباشرة.',
    dl_now: 'تحميل EXE',
    dl_setup_tag: 'مثبّت',
    dl2_t: 'مساعد التثبيت لويندوز',
    dl2_d: 'إعداد موجّه مع إنشاء اختصار على سطح المكتب وقائمة ابدأ.',
    dl_setup_btn: 'تحميل المثبّت',
    dl_bundle_tag: 'أرشيف',
    dl3_t: 'الحزمة الكاملة (ZIP)',
    dl3_d: 'أرشيف مضغوط يحتوي ملفات اللانشر للتشغيل المحمول.',
    dl_zip_btn: 'تحميل ZIP',
    dl_other: 'تبحث عن بصمات التحقق أو إصدارات سابقة؟',
    dl_all: 'تصفح كل الإصدارات على GitHub ←',
    faq_kicker: 'الأسئلة الشائعة',
    faq_title: 'إجابات مباشرة وواضحة.',
    q1: 'هل DragonLauncher مجاني ومفتوح المصدر؟',
    a1: 'نعم — مجاني 100% ومفتوح المصدر برخصة GPL-3.0. تصفح متاجر المودات وإنشاء النسخ لا يتطلبان أي حساب. للعب الجماعي يمكنك تسجيل الدخول بحساب Microsoft أو Ely.by أو LittleSkin، كما يدعم اللعب الأوفلاين بالكامل.',
    q2: 'كيف تعمل أوضاع الأداء على Java 17 وJava 21؟',
    a2: 'يمرّر DragonLauncher تلقائيًا -XX:+UnlockExperimentalVMOptions قبل أعلام G1GC التجريبية، ويمنع تعارض جامعي القمامة إذا أضفت ZGC أو غيره، ويضبط -Xms ويوقف تقطيع الذاكرة المشتركة. وسائط Java الخاصة بك لها الأولوية دائمًا.',
    q3: 'هل أستطيع تنزيل المودات أثناء التبديل بين التبويبات؟',
    a3: 'نعم. تنزيلات المودات والحزم تعمل بالخلفية عبر تدفقات HTTP/2 مضغوطة وكتابة مؤقتة سريعة مع إعادة محاولة تلقائية ومتابعة لحظية للتقدم.',
    q4: 'هل يدعم العربية من اليمين إلى اليسار (RTL) بالكامل؟',
    a4: 'نعم بالكامل. عند اختيار العربية تنعكس الشرائط الجانبية والتخطيط تلقائيًا إلى اليمين، مع تشكيل نص عربي سليم في الأزرار وخيارات التحديد وتلميحات الأدوات وترجمة شاملة للمتجر والإعدادات وتشخيص الانهيارات.',
    q5: 'أين تُحفظ النسخ والعوالم والنسخ الاحتياطية؟',
    a5: 'في مجلد %APPDATA%\\DragonLauncher\\ على ويندوز، و~/.local/share/DragonLauncher/ على لينكس، و~/Library/Application Support/DragonLauncher/ على ماك. كل نسخة معزولة داخل instances/<name>/.minecraft.',
    f_releases: 'الإصدارات',
    f_issues: 'المشاكل والاقتراحات',
    f_made: 'صُنع بإتقان بواسطة AHMADDRAGON · مبني بلغة Rust وIced',
    cmd_hint: 'استخدم ↑↓ وEnter للانتقال السريع',
  };

  function applyLang(lang) {
    html.lang = lang;
    html.dir = lang === 'ar' ? 'rtl' : 'ltr';
    document.querySelectorAll('[data-i18n]').forEach((el) => {
      const key = el.getAttribute('data-i18n');
      if (lang === 'ar' && AR[key]) el.textContent = AR[key];
      else if (EN[key]) el.textContent = EN[key];
    });
    const toggle = document.getElementById('langToggle');
    if (toggle) toggle.textContent = lang === 'ar' ? 'English' : 'العربية';
    const cmdInput = document.getElementById('cmdInput');
    if (cmdInput) {
      cmdInput.placeholder = lang === 'ar'
        ? 'اكتب أمرًا أو انتقل لأي قسم...'
        : 'Type a command or jump to section...';
    }
    try { localStorage.setItem('dl-web-lang', lang); } catch (_) {}
    renderSimulator();
    renderLab();
    updateOsBanner();
    renderCmdList();
  }

  /* -------------------- Interactive Launcher Simulator -------------------- */
  const simState = {
    inst: 'fabric',
    tab: 'play',
    running: false,
    launching: false,
    fps: 0,
    fpsTimer: null,
    instances: {
      fabric: {
        name: 'Fabric 1.21.4',
        loader: 'Fabric 0.16.10',
        version: '1.21.4',
        ram: 4,
        worlds: 4,
        shots: 18,
        noteEn: 'Survival SMP with Sodium, Lithium, and Iris Shaders enabled. Stable 360+ FPS on Ultra preset.',
        noteAr: 'عالم البقاء مع Sodium وLithium وIris Shaders. ثبات يتجاوز 360 إطارًا بوضع الأداء الفائق.',
        mods: [
          { id: 'sodium', name: 'Sodium', descEn: 'Modern rendering engine & massive FPS boost', descAr: 'محرك رندر حديث ورفع هائل للفريمات', dl: '58.4M', installed: true },
          { id: 'iris', name: 'Iris Shaders', descEn: 'Fast shader loader compatible with Sodium', descAr: 'مشغّل شيدرز سريع ومتوافق مع Sodium', dl: '31.2M', installed: true },
          { id: 'lithium', name: 'Lithium', descEn: 'Server & physics tick optimizer', descAr: 'تحسين الفيزياء وأداء العالم', dl: '42.9M', installed: false },
          { id: 'modmenu', name: 'Mod Menu', descEn: 'Clean in-game mod list & config screen', descAr: 'قائمة إعدادات المودات داخل اللعبة', dl: '49.1M', installed: false },
        ],
      },
      sodium: {
        name: 'Ultra FPS Pack',
        loader: 'NeoForge 21.4',
        version: '1.21.4',
        ram: 6,
        worlds: 2,
        shots: 9,
        noteEn: 'Competitive PvP build using Extreme profile, 50ms GC pause target, and AlwaysPreTouch heap.',
        noteAr: 'نسخة PvP تنافسية مع وضع الأقصى، توقف GC 50ms وتهيئة كاملة للذاكرة.',
        mods: [
          { id: 'embeddium', name: 'Embeddium', descEn: 'High-FPS NeoForge rendering overhaul', descAr: 'تحسين رندر عالي الأداء لـ NeoForge', dl: '24.6M', installed: true },
          { id: 'ferrite', name: 'FerriteCore', descEn: 'Cuts Minecraft RAM usage by up to 45%', descAr: 'يخفض استهلاك الرام حتى 45%', dl: '52.0M', installed: true },
          { id: 'entitycull', name: 'Entity Culling', descEn: 'Skip rendering hidden entities & tiles', descAr: 'تجاهل رسم الكيانات المخفية', dl: '28.3M', installed: false },
        ],
      },
      forge: {
        name: 'Modded SMP',
        loader: 'Forge 47.3',
        version: '1.20.1',
        ram: 8,
        worlds: 6,
        shots: 34,
        noteEn: 'Create + Alex\'s Mobs kitchen-sink pack tuned with Aikar G1GC & StringDeduplication.',
        noteAr: 'حزمة Create ومودات استكشاف مضبوطة بأعلام Aikar G1GC وتقليل تكرار النصوص.',
        mods: [
          { id: 'create', name: 'Create', descEn: 'Kinetic machinery & aesthetic engineering', descAr: 'آلات حركية وهندسة ميكانيكية مذهلة', dl: '94.1M', installed: true },
          { id: 'jei', name: 'JEI (Just Enough Items)', descEn: 'Recipe & item lookup overlay', descAr: 'عرض جميع وصفات الصنع بسهولة', dl: '185M', installed: true },
          { id: 'journeymap', name: 'JourneyMap', descEn: 'Real-time minimap & waypoints', descAr: 'خريطة مصغرة فورية ونقاط انتقال', dl: '110M', installed: false },
        ],
      },
    },
    logs: [
      '[DragonLauncher] Ready — Rust native runtime initialized (18 MB RAM)',
      '[JVM] Selected Java 21 · Aikar G1GC preset verified',
    ],
  };

  function toggleSimLaunch() {
    const inst = simState.instances[simState.inst];
    if (simState.running || simState.launching) {
      simState.running = false;
      simState.launching = false;
      clearInterval(simState.fpsTimer);
      simState.fps = 0;
      simState.logs.push(`[Process] Stopped ${inst.name} cleanly (exit code 0)`);
      renderSimulator();
      return;
    }

    simState.launching = true;
    simState.logs = [
      `[DragonLauncher] Launching ${inst.name} (${inst.loader})...`,
      `[JVM] -Xms${inst.ram * 512}M -Xmx${inst.ram * 1024}M -XX:+UnlockExperimentalVMOptions -XX:+UseG1GC -XX:+PerfDisableSharedMem`,
      `[Assets] Verified 3,842 cached assets in 14 ms`,
    ];
    renderSimulator();

    setTimeout(() => {
      if (!simState.launching) return;
      simState.launching = false;
      simState.running = true;
      simState.fps = 390 + Math.floor(Math.random() * 85);
      simState.logs.push(`[Minecraft] OpenGL 4.6 · LWJGL 3.3.3 initialized`);
      simState.logs.push(`[Telemetry] Game running smoothly at ${simState.fps} FPS`);
      renderSimulator();

      clearInterval(simState.fpsTimer);
      simState.fpsTimer = setInterval(() => {
        if (!simState.running) return;
        simState.fps = Math.max(320, Math.min(540, simState.fps + Math.floor((Math.random() - 0.48) * 18)));
        const badge = document.getElementById('simFpsBadge');
        if (badge) {
          badge.textContent = isAr() ? `يعمل · ${simState.fps} FPS` : `Running · ${simState.fps} FPS`;
        }
      }, 900);
    }, 850);
  }

  function renderSimulator() {
    const container = document.getElementById('simContent');
    if (!container) return;
    const ar = isAr();
    const inst = simState.instances[simState.inst];
    const installedCount = inst.mods.filter((m) => m.installed).length;

    // Sync active sidebar button & subtitle
    document.querySelectorAll('[data-sim-inst]').forEach((btn) => {
      const id = btn.getAttribute('data-sim-inst');
      btn.classList.toggle('active', id === simState.inst);
      const sub = btn.querySelector('.sim-inst-sub');
      if (sub && simState.instances[id]) {
        const it = simState.instances[id];
        sub.textContent = `${it.loader.split(' ')[0]} · ${it.ram} GB`;
      }
    });

    document.querySelectorAll('[data-sim-tab]').forEach((btn) => {
      btn.classList.toggle('active', btn.getAttribute('data-sim-tab') === simState.tab);
    });

    if (simState.tab === 'play') {
      const playText = simState.launching
        ? (ar ? 'جارٍ التشغيل...' : 'Launching...')
        : simState.running
          ? (ar ? 'إيقاف اللعبة' : 'Stop Game')
          : (ar ? 'تشغيل الآن' : 'Play Now');
      const statusText = simState.launching
        ? (ar ? 'جارٍ تهيئة JVM...' : 'Booting JVM...')
        : simState.running
          ? (ar ? `يعمل · ${simState.fps} FPS` : `Running · ${simState.fps} FPS`)
          : (ar ? 'جاهز للتشغيل' : 'Ready to Launch');

      container.innerHTML = `
        <div class="sim-hero-panel">
          <div class="sim-hero-top">
            <div class="sim-hero-id">
              <div class="sim-hero-logo"><img src="assets/dragon_logo.png" alt="DragonLauncher" /></div>
              <div>
                <div class="sim-hero-title">${inst.name}</div>
                <div class="sim-hero-badges">
                  <span class="sim-pill">${inst.loader}</span>
                  <span class="sim-pill amber">${inst.ram}.0 GB RAM</span>
                  ${simState.running ? `<span class="sim-pill emerald" id="simFpsBadge">${statusText}</span>` : ''}
                </div>
              </div>
            </div>
            <button type="button" id="simPlayBtn" class="sim-play-btn ${simState.running ? 'running' : ''}">
              <span>${simState.running ? '■' : '▶'}</span>
              <span>${playText}</span>
            </button>
          </div>
          <div class="sim-stats-strip">
            <span class="sim-stat-chip">${installedCount} ${ar ? 'مودات مثبّتة' : 'Mods'}</span>
            <span class="sim-stat-chip">${inst.worlds} ${ar ? 'عوالم' : 'Worlds'}</span>
            <span class="sim-stat-chip">${inst.shots} ${ar ? 'لقطات' : 'Screenshots'}</span>
          </div>
        </div>
        <div class="sim-split">
          <div class="sim-card">
            <h4>${ar ? 'ملاحظات النسخة' : 'Instance Notes'}</h4>
            <p>${ar ? inst.noteAr : inst.noteEn}</p>
          </div>
          <div class="sim-card sim-brand-card">
            <img src="assets/dragon_logo.png" alt="DragonLauncher" />
            <strong>DragonLauncher v0.5.3</strong>
            <span class="sim-telemetry">${statusText}</span>
          </div>
        </div>
      `;
      const playBtn = document.getElementById('simPlayBtn');
      if (playBtn) playBtn.addEventListener('click', toggleSimLaunch);
    } else if (simState.tab === 'store') {
      const rows = inst.mods.map((m) => `
        <div class="sim-mod-row">
          <div class="sim-mod-info">
            <strong>${m.name} <span style="color:var(--amber);font-family:var(--font-mono);font-size:0.7rem">↓ ${m.dl}</span></strong>
            <span>${ar ? m.descAr : m.descEn}</span>
          </div>
          <button type="button" class="sim-mod-btn ${m.installed ? 'installed' : ''}" data-sim-mod="${m.id}">
            ${m.installed ? (ar ? '✓ مثبّت' : '✓ Installed') : (ar ? 'تثبيت' : 'Install')}
          </button>
        </div>
      `).join('');
      container.innerHTML = `<div class="sim-mod-list">${rows}</div>`;
      container.querySelectorAll('[data-sim-mod]').forEach((btn) => {
        btn.addEventListener('click', () => {
          const mod = inst.mods.find((m) => m.id === btn.getAttribute('data-sim-mod'));
          if (!mod) return;
          mod.installed = !mod.installed;
          simState.logs.push(`[ModStore] ${mod.installed ? 'Installed' : 'Removed'} ${mod.name} (${inst.name})`);
          showToast(
            mod.installed
              ? (ar ? `تم تثبيت ${mod.name} في الخلفية` : `Installed ${mod.name} in background`)
              : (ar ? `تمت إزالة ${mod.name}` : `Removed ${mod.name}`)
          );
          renderSimulator();
        });
      });
    } else if (simState.tab === 'ram') {
      const pct = Math.round((inst.ram / 16) * 100);
      container.innerHTML = `
        <div class="sim-ram-box">
          <div class="sim-ram-head">
            <strong>${ar ? 'الذاكرة المخصصة للنسخة' : 'Allocated Memory'}</strong>
            <span class="sim-ram-val">${inst.ram}.0 GB</span>
          </div>
          <input id="simRamRange" class="sim-range" type="range" min="2" max="12" step="1" value="${inst.ram}" />
          <div style="display:flex;justify-content:space-between;font-size:0.75rem;color:var(--ink-2);font-family:var(--font-mono)">
            <span>-Xms${inst.ram * 512}M -Xmx${inst.ram * 1024}M</span>
            <span>${inst.ram} / 16 GB (${pct}%)</span>
          </div>
        </div>
        <div class="sim-card">
          <h4>${ar ? 'أعلام JVM المدمجة تلقائيًا' : 'Auto-merged JVM Preset'}</h4>
          <p style="font-family:var(--font-mono);font-size:0.72rem;direction:ltr;text-align:left;color:#bae6fd">
            -XX:+UnlockExperimentalVMOptions -XX:+UseG1GC -XX:+PerfDisableSharedMem -XX:+UseStringDeduplication -XX:MaxGCPauseMillis=100
          </p>
        </div>
      `;
      const slider = document.getElementById('simRamRange');
      if (slider) {
        slider.addEventListener('input', (e) => {
          inst.ram = parseInt(e.target.value, 10);
          renderSimulator();
        });
      }
    } else if (simState.tab === 'logs') {
      const lines = simState.logs.map((l) => {
        const cls = l.includes('Telemetry') || l.includes('Verified') ? 't-ok' : l.includes('JVM') ? 't-cy' : 't-am';
        return `<div class="${cls}">${l}</div>`;
      }).join('');
      container.innerHTML = `<div class="sim-log-box">${lines}</div>`;
    }
  }

  document.querySelectorAll('[data-sim-inst]').forEach((btn) => {
    btn.addEventListener('click', () => {
      simState.inst = btn.getAttribute('data-sim-inst');
      renderSimulator();
    });
  });

  document.querySelectorAll('[data-sim-tab]').forEach((btn) => {
    btn.addEventListener('click', () => {
      simState.tab = btn.getAttribute('data-sim-tab');
      renderSimulator();
    });
  });

  // Gentle 3D perspective tilt on simulator window
  const simStage = document.getElementById('simStage');
  const simWindow = document.getElementById('simWindow');
  if (simStage && simWindow && !reducedMotion) {
    simStage.addEventListener('mousemove', (e) => {
      const rect = simStage.getBoundingClientRect();
      const x = (e.clientX - rect.left) / rect.width - 0.5;
      const y = (e.clientY - rect.top) / rect.height - 0.5;
      simWindow.style.transform = `rotateY(${(x * 5).toFixed(2)}deg) rotateX(${(-y * 4).toFixed(2)}deg)`;
    });
    simStage.addEventListener('mouseleave', () => {
      simWindow.style.transform = 'rotateY(0deg) rotateX(0deg)';
    });
  }

  /* -------------------- Interactive Performance & JVM Lab -------------------- */
  let labProfile = 'performance';
  let labRamGb = 4;

  function computeJvmFlags(profile, ramGb) {
    const ramMb = ramGb * 1024;
    if (profile === 'default') {
      return {
        pause: 'Auto',
        fps: 'Baseline',
        render: 'Default',
        flags: [`-Xmx${ramMb}M`],
        tweaksEn: ['No options.txt modifications'],
        tweaksAr: ['لا تعديلات على options.txt'],
      };
    }

    const args = [];
    const xms = profile === 'lowend'
      ? Math.max(512, Math.floor(ramMb / 4))
      : (profile === 'ultra' || profile === 'extreme')
        ? ramMb
        : Math.max(1024, Math.floor(ramMb / 2));
    args.push(`-Xms${xms}M`, `-Xmx${ramMb}M`);

    if (profile !== 'lowend') args.push('-XX:+UnlockExperimentalVMOptions');
    args.push('-XX:+UseG1GC', '-XX:+ParallelRefProcEnabled', '-XX:+DisableExplicitGC', '-XX:+PerfDisableSharedMem');

    const pauseMs = profile === 'balanced' || profile === 'lowend' ? 200 : profile === 'performance' ? 100 : 50;
    args.push(`-XX:MaxGCPauseMillis=${pauseMs}`);

    if (profile === 'lowend') {
      args.push('-XX:+TieredCompilation', '-XX:TieredStopAtLevel=1', '-XX:ReservedCodeCacheSize=128M');
    } else if (profile === 'balanced') {
      args.push('-XX:+TieredCompilation', '-XX:+UseStringDeduplication', '-XX:G1NewSizePercent=20', '-XX:G1MaxNewSizePercent=30', '-XX:InitiatingHeapOccupancyPercent=20', '-XX:G1ReservePercent=15', '-XX:ReservedCodeCacheSize=256M');
    } else {
      args.push(
        '-XX:+TieredCompilation',
        '-XX:+UseStringDeduplication',
        '-XX:G1NewSizePercent=30',
        '-XX:G1MaxNewSizePercent=40',
        '-XX:InitiatingHeapOccupancyPercent=15',
        '-XX:G1ReservePercent=20',
        '-XX:G1HeapWastePercent=5',
        '-XX:G1MixedGCCountTarget=4',
        '-XX:G1MixedGCLiveThresholdPercent=90',
        '-XX:G1RSetUpdatingPauseTimePercent=5',
        '-XX:SurvivorRatio=32',
        '-XX:MaxTenuringThreshold=1'
      );
      if ((profile === 'ultra' || profile === 'extreme') && ramMb >= 4096) {
        args.push('-XX:+AlwaysPreTouch');
      }
      if ((profile === 'ultra' || profile === 'extreme') && ramMb >= 8192) {
        args.push('-XX:G1HeapRegionSize=16M');
      } else if (ramMb >= 4096) {
        args.push('-XX:G1HeapRegionSize=8M');
      }
      args.push(`-XX:ReservedCodeCacheSize=${profile === 'performance' ? 384 : 512}M`);
    }

    const meta = {
      balanced: {
        fps: '+22%', render: '12 chunks', renderAr: '12 تشنك',
        tweaksEn: ['renderDistance: 12', 'simulationDistance: 12', 'particles: Decreased'],
        tweaksAr: ['مسافة العرض: 12', 'مسافة المحاكاة: 12', 'الجسيمات: مخفّضة'],
      },
      performance: {
        fps: '+45%', render: '10 chunks', renderAr: '10 تشنك',
        tweaksEn: ['renderDistance: 10', 'entityShadows: false', 'renderClouds: false', 'mipmapLevels: 3'],
        tweaksAr: ['مسافة العرض: 10', 'ظلال الكيانات: مغلقة', 'الغيوم: مغلقة', 'mipmap: 3'],
      },
      ultra: {
        fps: '+70%', render: '8 chunks', renderAr: '8 تشنك',
        tweaksEn: ['renderDistance: 8', 'smoothLighting: false', 'ambientOcclusion: false', 'graphicsMode: Fast'],
        tweaksAr: ['مسافة العرض: 8', 'إضاءة ناعمة: مغلقة', 'AO: مغلق', 'رسوميات: سريعة'],
      },
      extreme: {
        fps: '+95%', render: '6 chunks', renderAr: '6 تشنك',
        tweaksEn: ['renderDistance: 6', 'simulationDistance: 5', 'mipmapLevels: 0', 'enableVsync: false', 'bobView: false'],
        tweaksAr: ['مسافة العرض: 6', 'المحاكاة: 5', 'بدون Mipmaps', 'إيقاف VSync', 'إيقاف التمايل'],
      },
      lowend: {
        fps: '+60%', render: '6 chunks', renderAr: '6 تشنك',
        tweaksEn: ['renderDistance: 6', 'TieredStopAtLevel=1', 'graphicsMode: Fast', 'particles: Minimal'],
        tweaksAr: ['مسافة العرض: 6', 'تخفيف JIT للمعالج', 'رسوميات: سريعة', 'أقل جسيمات'],
      },
    }[profile];

    return {
      pause: `${pauseMs} ms`,
      fps: meta.fps,
      render: isAr() ? meta.renderAr : meta.render,
      flags: args,
      tweaksEn: meta.tweaksEn,
      tweaksAr: meta.tweaksAr,
    };
  }

  function renderLab() {
    const out = computeJvmFlags(labProfile, labRamGb);
    const pauseEl = document.getElementById('labPause');
    const fpsEl = document.getElementById('labFps');
    const renderEl = document.getElementById('labRender');
    const flagsEl = document.getElementById('jvmFlagsOutput');
    const tweaksEl = document.getElementById('labTweaks');
    const ramOut = document.getElementById('labRamOutput');

    if (ramOut) ramOut.textContent = `${labRamGb} GB (${labRamGb * 1024} MB)`;
    if (pauseEl) pauseEl.textContent = out.pause;
    if (fpsEl) fpsEl.textContent = out.fps;
    if (renderEl) renderEl.textContent = out.render;
    if (flagsEl) flagsEl.textContent = out.flags.join(' ');
    if (tweaksEl) {
      const list = isAr() ? out.tweaksAr : out.tweaksEn;
      tweaksEl.innerHTML = list.map((t) => `<span class="tweak-pill">${t}</span>`).join('');
    }
    document.querySelectorAll('#profilePicker .prof-btn').forEach((btn) => {
      btn.classList.toggle('active', btn.getAttribute('data-profile') === labProfile);
    });
  }

  document.querySelectorAll('#profilePicker .prof-btn').forEach((btn) => {
    btn.addEventListener('click', () => {
      labProfile = btn.getAttribute('data-profile');
      renderLab();
    });
  });

  const labRamSlider = document.getElementById('labRamSlider');
  if (labRamSlider) {
    labRamSlider.addEventListener('input', (e) => {
      labRamGb = parseInt(e.target.value, 10);
      renderLab();
    });
  }

  const copyFlagsBtn = document.getElementById('copyFlagsBtn');
  if (copyFlagsBtn) {
    copyFlagsBtn.addEventListener('click', () => {
      const flags = document.getElementById('jvmFlagsOutput')?.textContent || '';
      copyText(flags, 'JVM flags copied to clipboard ✓', 'تم نسخ أعلام JVM إلى الحافظة ✓');
    });
  }

  const copyBuildBtn = document.getElementById('copyBuildBtn');
  if (copyBuildBtn) {
    copyBuildBtn.addEventListener('click', () => {
      copyText(
        'git clone https://github.com/Ahmaddragon11/DragonLauncher && cd DragonLauncher && cargo build --release',
        'Build command copied ✓',
        'تم نسخ أمر البناء ✓'
      );
    });
  }

  /* -------------------- Spotlight Card Sheen & Magnetic Buttons -------------------- */
  if (!reducedMotion) {
    document.querySelectorAll('.spotlight-card').forEach((card) => {
      card.addEventListener('mousemove', (e) => {
        const r = card.getBoundingClientRect();
        card.style.setProperty('--mx', `${e.clientX - r.left}px`);
        card.style.setProperty('--my', `${e.clientY - r.top}px`);
      });
    });

    document.querySelectorAll('.magnetic').forEach((btn) => {
      btn.addEventListener('mousemove', (e) => {
        const r = btn.getBoundingClientRect();
        const dx = (e.clientX - (r.left + r.width / 2)) * 0.14;
        const dy = (e.clientY - (r.top + r.height / 2)) * 0.18;
        btn.style.transform = `translate(${dx.toFixed(1)}px, ${(dy - 2).toFixed(1)}px)`;
      });
      btn.addEventListener('mouseleave', () => {
        btn.style.transform = '';
      });
    });
  }

  /* -------------------- Scroll Progress, Header & Reveal Observer -------------------- */
  const header = document.getElementById('siteHeader');
  const progressBar = document.getElementById('scrollProgress');
  function onScroll() {
    const y = window.scrollY;
    if (header) header.classList.toggle('scrolled', y > 24);
    if (progressBar) {
      const max = Math.max(1, document.documentElement.scrollHeight - window.innerHeight);
      progressBar.style.width = `${Math.min(100, (y / max) * 100)}%`;
    }
  }
  window.addEventListener('scroll', onScroll, { passive: true });
  onScroll();

  const io = new IntersectionObserver((entries) => {
    entries.forEach((entry) => {
      if (!entry.isIntersecting) return;
      entry.target.classList.add('visible');

      entry.target.querySelectorAll('.bench-fill[data-fill]').forEach((bar) => {
        bar.style.width = bar.getAttribute('data-fill');
      });

      entry.target.querySelectorAll('[data-count]').forEach((el) => {
        if (el.dataset.counted) return;
        el.dataset.counted = '1';
        const target = parseInt(el.getAttribute('data-count'), 10);
        if (reducedMotion) { el.textContent = target; return; }
        let start = null;
        const step = (ts) => {
          if (!start) start = ts;
          const p = Math.min(1, (ts - start) / 1000);
          el.textContent = Math.round(target * (1 - Math.pow(1 - p, 3)));
          if (p < 1) requestAnimationFrame(step);
        };
        requestAnimationFrame(step);
      });

      io.unobserve(entry.target);
    });
  }, { threshold: 0.12 });

  document.querySelectorAll('.reveal').forEach((el) => io.observe(el));

  /* -------------------- OS Detection & Live GitHub Release Sync -------------------- */
  function detectOs() {
    const ua = (navigator.userAgentData?.platform || navigator.userAgent || '').toLowerCase();
    if (ua.includes('win')) return 'windows';
    if (ua.includes('mac') || ua.includes('darwin')) return 'macos';
    if (ua.includes('linux')) return 'linux';
    return 'windows';
  }
  const detectedOs = detectOs();

  function updateOsBanner() {
    const banner = document.getElementById('osBanner');
    const heroText = document.getElementById('heroDownloadText');
    const heroBtn = document.getElementById('heroDownloadBtn');
    const ar = isAr();

    if (detectedOs === 'windows') {
      if (banner) banner.textContent = ar ? 'النظام المكتشف: Windows x64 — جاهز للتحميل الفوري' : 'Detected OS: Windows x64 — Ready for instant download';
      if (heroText) heroText.textContent = ar ? 'حمّل لويندوز' : 'Download for Windows';
    } else if (detectedOs === 'linux') {
      if (banner) banner.textContent = ar ? 'النظام المكتشف: Linux — استخدم أمر البناء السريع بالأسفل أو إصدارات GitHub' : 'Detected OS: Linux — Use the Rust build command below or GitHub Releases';
      if (heroText) heroText.textContent = ar ? 'خيارات التحميل للينكس' : 'Download for Linux';
      if (heroBtn) heroBtn.href = '#download';
    } else if (detectedOs === 'macos') {
      if (banner) banner.textContent = ar ? 'النظام المكتشف: macOS — ابنِ محليًا عبر Rust أو تصفح إصدارات GitHub' : 'Detected OS: macOS — Build natively via Rust or check GitHub Releases';
      if (heroText) heroText.textContent = ar ? 'خيارات التحميل لماك' : 'Download for macOS';
      if (heroBtn) heroBtn.href = '#download';
    }
  }

  // Silently sync latest release & stars from GitHub API with zero failure impact
  fetch('https://api.github.com/repos/Ahmaddragon11/DragonLauncher')
    .then((r) => (r.ok ? r.json() : null))
    .then((repo) => {
      if (repo && typeof repo.stargazers_count === 'number') {
        const el = document.getElementById('ghStars');
        if (el) el.textContent = `★ ${repo.stargazers_count}`;
      }
    })
    .catch(() => {});

  fetch('https://api.github.com/repos/Ahmaddragon11/DragonLauncher/releases/latest')
    .then((r) => (r.ok ? r.json() : null))
    .then((rel) => {
      if (!rel || !rel.tag_name || !Array.isArray(rel.assets)) return;
      const tag = rel.tag_name;
      const findAsset = (pred) => rel.assets.find((a) => pred(a.name.toLowerCase()));
      const exe = findAsset((n) => n.includes('dragonlauncher') && n.endsWith('.exe'));
      const setup = findAsset((n) => n.includes('installer') && n.endsWith('.exe'));
      const zip = findAsset((n) => n.endsWith('.zip'));
      const fmtMb = (b) => `${(b / 1048576).toFixed(1)} MB`;

      if (exe) {
        const l1 = document.getElementById('dl1Link');
        const m1 = document.getElementById('dl1Meta');
        if (l1) l1.href = exe.browser_download_url;
        if (m1) m1.textContent = `${exe.name} · ${fmtMb(exe.size)}`;
        if (detectedOs === 'windows') {
          const hb = document.getElementById('heroDownloadBtn');
          if (hb) hb.href = exe.browser_download_url;
        }
      }
      if (setup) {
        const l2 = document.getElementById('dl2Link');
        const m2 = document.getElementById('dl2Meta');
        if (l2) l2.href = setup.browser_download_url;
        if (m2) m2.textContent = `${setup.name} · ${fmtMb(setup.size)}`;
      }
      if (zip) {
        const l3 = document.getElementById('dl3Link');
        const m3 = document.getElementById('dl3Meta');
        if (l3) l3.href = zip.browser_download_url;
        if (m3) m3.textContent = `${zip.name} · ${fmtMb(zip.size)}`;
      }
      const eye = document.getElementById('releaseEyebrow');
      if (eye && !isAr()) eye.textContent = `RELEASE ${tag} · 100% NATIVE RUST`;
    })
    .catch(() => {});

  /* -------------------- Lightbox Gallery -------------------- */
  const galleryItems = Array.from(document.querySelectorAll('#galleryGrid .gallery-item'));
  const lightbox = document.getElementById('lightbox');
  const lbImg = document.getElementById('lbImg');
  const lbCap = document.getElementById('lbCap');
  let lbIdx = 0;

  function openLightbox(idx) {
    lbIdx = (idx + galleryItems.length) % galleryItems.length;
    const fig = galleryItems[lbIdx];
    const img = fig.querySelector('img');
    const cap = fig.querySelector('figcaption span');
    if (lbImg && img) { lbImg.src = img.src; lbImg.alt = img.alt; }
    if (lbCap && cap) lbCap.textContent = cap.textContent;
    lightbox?.classList.add('open');
  }

  function closeLightbox() { lightbox?.classList.remove('open'); }

  galleryItems.forEach((fig, i) => fig.addEventListener('click', () => openLightbox(i)));
  document.getElementById('lbClose')?.addEventListener('click', closeLightbox);
  document.getElementById('lbPrev')?.addEventListener('click', () => openLightbox(lbIdx - 1));
  document.getElementById('lbNext')?.addEventListener('click', () => openLightbox(lbIdx + 1));
  lightbox?.addEventListener('click', (e) => { if (e.target === lightbox) closeLightbox(); });

  /* -------------------- FAQ Accordion -------------------- */
  document.querySelectorAll('.faq-q').forEach((btn) => {
    btn.addEventListener('click', () => {
      const item = btn.parentElement;
      const wasOpen = item.classList.contains('open');
      document.querySelectorAll('.faq-item.open').forEach((o) => {
        o.classList.remove('open');
        o.querySelector('.faq-q')?.setAttribute('aria-expanded', 'false');
      });
      if (!wasOpen) {
        item.classList.add('open');
        btn.setAttribute('aria-expanded', 'true');
      }
    });
  });

  /* -------------------- Mobile Menu -------------------- */
  const mobileMenuBtn = document.getElementById('mobileMenuBtn');
  const navLinks = document.getElementById('navLinks');
  mobileMenuBtn?.addEventListener('click', () => navLinks?.classList.toggle('open'));
  navLinks?.querySelectorAll('a').forEach((a) => a.addEventListener('click', () => navLinks.classList.remove('open')));

  /* -------------------- Command Palette (Ctrl+K) -------------------- */
  const cmdModal = document.getElementById('cmdModal');
  const cmdInput = document.getElementById('cmdInput');
  const cmdList = document.getElementById('cmdList');
  let cmdIndex = 0;

  const COMMANDS = [
    { en: 'Download DragonLauncher', ar: 'تحميل DragonLauncher', kbd: 'D', run: () => document.getElementById('download')?.scrollIntoView({ behavior: 'smooth' }) },
    { en: 'Try Interactive Performance Lab', ar: 'تجربة مختبر الأداء وJVM', kbd: 'L', run: () => document.getElementById('lab')?.scrollIntoView({ behavior: 'smooth' }) },
    { en: 'Explore Features & Architecture', ar: 'استعراض المميزات والهندسة', kbd: 'F', run: () => document.getElementById('features')?.scrollIntoView({ behavior: 'smooth' }) },
    { en: 'View Screenshot Gallery', ar: 'عرض معرض الصور', kbd: 'G', run: () => document.getElementById('gallery')?.scrollIntoView({ behavior: 'smooth' }) },
    { en: 'Toggle Language (English / العربية)', ar: 'تبديل اللغة (العربية / English)', kbd: 'A', run: () => applyLang(isAr() ? 'en' : 'ar') },
    { en: 'Copy Rust Build Command', ar: 'نسخ أمر البناء من المصدر', kbd: 'C', run: () => copyText('git clone https://github.com/Ahmaddragon11/DragonLauncher && cd DragonLauncher && cargo build --release', 'Build command copied ✓', 'تم نسخ أمر البناء ✓') },
    { en: 'Open GitHub Repository', ar: 'فتح مستودع GitHub', kbd: '↗', run: () => window.open('https://github.com/Ahmaddragon11/DragonLauncher', '_blank', 'noopener') },
  ];

  function filteredCmds() {
    const q = (cmdInput?.value || '').trim().toLowerCase();
    return COMMANDS.filter((c) => !q || c.en.toLowerCase().includes(q) || c.ar.includes(q));
  }

  function renderCmdList() {
    if (!cmdList) return;
    const list = filteredCmds();
    if (cmdIndex >= list.length) cmdIndex = 0;
    cmdList.innerHTML = list.map((c, i) => `
      <button type="button" class="cmd-item ${i === cmdIndex ? 'selected' : ''}" data-cmd-i="${i}">
        <span>${isAr() ? c.ar : c.en}</span>
        <span class="kbd">${c.kbd}</span>
      </button>
    `).join('');
    cmdList.querySelectorAll('.cmd-item').forEach((btn) => {
      btn.addEventListener('click', () => {
        const idx = parseInt(btn.getAttribute('data-cmd-i'), 10);
        closeCmd();
        list[idx]?.run();
      });
    });
  }

  function openCmd() {
    cmdModal?.classList.add('open');
    if (cmdInput) { cmdInput.value = ''; cmdInput.focus(); }
    cmdIndex = 0;
    renderCmdList();
  }

  function closeCmd() { cmdModal?.classList.remove('open'); }

  document.getElementById('openCmdBtn')?.addEventListener('click', openCmd);
  cmdModal?.addEventListener('click', (e) => { if (e.target === cmdModal) closeCmd(); });
  cmdInput?.addEventListener('input', () => { cmdIndex = 0; renderCmdList(); });

  document.addEventListener('keydown', (e) => {
    if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'k') {
      e.preventDefault();
      if (cmdModal?.classList.contains('open')) closeCmd();
      else openCmd();
      return;
    }
    if (cmdModal?.classList.contains('open')) {
      const list = filteredCmds();
      if (e.key === 'Escape') { closeCmd(); }
      else if (e.key === 'ArrowDown') { e.preventDefault(); cmdIndex = (cmdIndex + 1) % Math.max(1, list.length); renderCmdList(); }
      else if (e.key === 'ArrowUp') { e.preventDefault(); cmdIndex = (cmdIndex - 1 + Math.max(1, list.length)) % Math.max(1, list.length); renderCmdList(); }
      else if (e.key === 'Enter' && list[cmdIndex]) { e.preventDefault(); closeCmd(); list[cmdIndex].run(); }
      return;
    }
    if (lightbox?.classList.contains('open')) {
      if (e.key === 'Escape') closeLightbox();
      else if (e.key === 'ArrowLeft') openLightbox(lbIdx - 1);
      else if (e.key === 'ArrowRight') openLightbox(lbIdx + 1);
    }
  });

  /* -------------------- Volumetric Aurora & Luminous Dust Canvas -------------------- */
  const canvas = document.getElementById('auroraCanvas');
  if (canvas) {
    const ctx = canvas.getContext('2d');
    let W = 0, H = 0, mx = 0.5, my = 0.3, t = 0;
    let specks = [];

    function resize() {
      const dpr = Math.min(window.devicePixelRatio || 1, 1.5);
      W = window.innerWidth;
      H = window.innerHeight;
      canvas.width = W * dpr;
      canvas.height = H * dpr;
      canvas.style.width = `${W}px`;
      canvas.style.height = `${H}px`;
      ctx.setTransform(dpr, 0, 0, dpr, 0, 0);

      const count = Math.min(48, Math.floor(W / 28));
      specks = Array.from({ length: count }, () => ({
        x: Math.random() * W,
        y: Math.random() * H,
        r: Math.random() * 1.6 + 0.4,
        vy: -(Math.random() * 0.28 + 0.08),
        vx: (Math.random() - 0.5) * 0.16,
        phase: Math.random() * Math.PI * 2,
        warm: Math.random() < 0.28,
      }));
    }

    window.addEventListener('mousemove', (e) => {
      mx = e.clientX / Math.max(1, W);
      my = e.clientY / Math.max(1, H);
    }, { passive: true });

    function drawFrame() {
      t += 0.0045;
      ctx.clearRect(0, 0, W, H);

      // Soft volumetric aurora light ribbons
      const ox = (mx - 0.5) * 90;
      const oy = (my - 0.5) * 60;

      const grad1 = ctx.createRadialGradient(
        W * 0.25 + Math.sin(t) * 80 + ox,
        H * 0.22 + Math.cos(t * 0.8) * 50 + oy,
        20,
        W * 0.25 + ox,
        H * 0.22 + oy,
        Math.max(W, H) * 0.48
      );
      grad1.addColorStop(0, 'rgba(34, 211, 238, 0.12)');
      grad1.addColorStop(0.5, 'rgba(14, 165, 233, 0.04)');
      grad1.addColorStop(1, 'transparent');
      ctx.fillStyle = grad1;
      ctx.fillRect(0, 0, W, H);

      const grad2 = ctx.createRadialGradient(
        W * 0.78 + Math.cos(t * 0.9) * 70 - ox * 0.6,
        H * 0.34 + Math.sin(t * 0.7) * 55 - oy * 0.5,
        20,
        W * 0.78,
        H * 0.34,
        Math.max(W, H) * 0.42
      );
      grad2.addColorStop(0, 'rgba(245, 158, 11, 0.085)');
      grad2.addColorStop(0.5, 'rgba(234, 88, 12, 0.025)');
      grad2.addColorStop(1, 'transparent');
      ctx.fillStyle = grad2;
      ctx.fillRect(0, 0, W, H);

      // Drifting luminous micro-sparks
      for (let i = 0; i < specks.length; i++) {
        const s = specks[i];
        s.phase += 0.015;
        s.x += s.vx + Math.sin(s.phase) * 0.15;
        s.y += s.vy;
        if (s.y < -10) { s.y = H + 10; s.x = Math.random() * W; }
        if (s.x < -10) s.x = W + 10;
        if (s.x > W + 10) s.x = -10;

        const alpha = 0.22 + 0.35 * (0.5 + 0.5 * Math.sin(s.phase * 2));
        ctx.beginPath();
        ctx.arc(s.x, s.y, s.r, 0, Math.PI * 2);
        ctx.fillStyle = s.warm
          ? `rgba(251, 191, 36, ${alpha.toFixed(3)})`
          : `rgba(56, 189, 248, ${alpha.toFixed(3)})`;
        ctx.fill();
      }

      if (!reducedMotion) requestAnimationFrame(drawFrame);
    }

    window.addEventListener('resize', resize);
    resize();
    drawFrame();
  }

  /* -------------------- Init Language & First Render -------------------- */
  let savedLang = null;
  try { savedLang = localStorage.getItem('dl-web-lang'); } catch (_) {}
  const initialLang = savedLang === 'ar' || (!savedLang && /^ar\b/i.test(navigator.language || '')) ? 'ar' : 'en';
  document.getElementById('langToggle')?.addEventListener('click', () => {
    applyLang(isAr() ? 'en' : 'ar');
  });
  applyLang(initialLang);
})();
