use vodka_linux_launcher::{discord, playtime, runtimes};
use eframe::egui;
use egui_phosphor::regular as icons;
use std::path::Path;
use vodka_linux_launcher::config::LauncherConfig;
use vodka_linux_launcher::schema::{Control, Section, SETTINGS};
use vodka_linux_launcher::theme::{Palette, Theme};
use vodka_linux_launcher::{i18n, proton};

const OK_GREEN: egui::Color32 = egui::Color32::from_rgb(34, 197, 94);
const WARN_AMBER: egui::Color32 = egui::Color32::from_rgb(245, 158, 11);

fn c32(rgb: [u8; 3]) -> egui::Color32 {
    egui::Color32::from_rgb(rgb[0], rgb[1], rgb[2])
}

#[derive(PartialEq, Clone, Copy)]
enum Tab {
    Play,
    Settings,
    Saves,
    System,
    Logs,
}

fn apply_theme(ctx: &egui::Context, pal: Palette) {
    let mut v = if pal.is_dark { egui::Visuals::dark() } else { egui::Visuals::light() };
    v.window_fill = c32(pal.bg);
    v.panel_fill = c32(pal.bg);
    v.extreme_bg_color = c32(pal.input);
    v.faint_bg_color = c32(pal.card);
    v.selection.bg_fill = c32(pal.accent);
    v.selection.stroke = egui::Stroke::new(1.0_f32, egui::Color32::WHITE);
    v.widgets.noninteractive.bg_fill = c32(pal.card);
    v.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0_f32, c32(pal.border));
    v.widgets.noninteractive.fg_stroke = egui::Stroke::new(1.0_f32, c32(pal.text));
    v.widgets.inactive.bg_fill = c32(pal.card);
    v.widgets.inactive.weak_bg_fill = c32(pal.card);
    v.widgets.inactive.bg_stroke = egui::Stroke::new(1.0_f32, c32(pal.border));
    v.widgets.inactive.fg_stroke = egui::Stroke::new(1.0_f32, c32(pal.text));
    v.widgets.inactive.corner_radius = egui::CornerRadius::same(7);
    v.widgets.hovered.bg_fill = c32(pal.border);
    v.widgets.hovered.corner_radius = egui::CornerRadius::same(7);
    v.widgets.active.bg_fill = c32(pal.accent);
    v.widgets.active.corner_radius = egui::CornerRadius::same(7);
    ctx.set_visuals(v);
}

fn toggle_switch(ui: &mut egui::Ui, on: &mut bool, pal: Palette) -> egui::Response {
    let desired = egui::vec2(42.0, 22.0);
    let (rect, mut resp) = ui.allocate_exact_size(desired, egui::Sense::click());
    if resp.clicked() {
        *on = !*on;
        resp.mark_changed();
    }
    let how_on = ui.ctx().animate_bool_responsive(resp.id, *on);
    let bg = if *on { c32(pal.accent) } else { c32(pal.border) };
    let radius = rect.height() * 0.5;
    ui.painter().rect_filled(rect, radius, bg);
    let cx = egui::lerp((rect.left() + radius)..=(rect.right() - radius), how_on);
    ui.painter().circle_filled(egui::pos2(cx, rect.center().y), radius - 3.0, egui::Color32::WHITE);
    resp
}

struct SysInfo {
    cpu: String,
    ram_gb: String,
    gpu: String,
    kernel: String,
}

impl SysInfo {
    fn detect() -> Self {
        let cpu = std::fs::read_to_string("/proc/cpuinfo")
            .ok()
            .and_then(|s| s.lines().find(|l| l.starts_with("model name")).and_then(|l| l.split(":").nth(1)).map(|v| v.trim().to_string()))
            .unwrap_or_else(|| "CPU Linux".into());
        let ram_gb = std::fs::read_to_string("/proc/meminfo")
            .ok()
            .and_then(|s| s.lines().find(|l| l.starts_with("MemTotal:")).and_then(|l| l.split_whitespace().nth(1)).and_then(|kb| kb.parse::<f64>().ok()).map(|kb| format!("{:.1} GiB", kb / 1024.0 / 1024.0)))
            .unwrap_or_else(|| "?".into());
        let gpu = std::process::Command::new("lspci")
            .output()
            .ok()
            .and_then(|o| String::from_utf8(o.stdout).ok())
            .and_then(|s| s.lines().find(|l| l.contains("VGA") || l.contains("3D controller")).and_then(|l| l.split(": ").nth(1)).map(|v| v.trim().to_string()))
            .unwrap_or_else(|| "GPU Vulkan/RADV".into());
        let kernel = std::fs::read_to_string("/proc/sys/kernel/osrelease")
            .map(|s| s.trim().to_string())
            .unwrap_or_else(|_| "Linux".into());
        Self { cpu, ram_gb, gpu, kernel }
    }
}

struct VodkaApp {
    cfg: LauncherConfig,
    tab: Tab,
    section: Section,
    status: String,
    last_ini_mtime: Option<std::time::SystemTime>,
    last_ini_poll: std::time::Instant,
    search: String,
    sys: SysInfo,
    log_text: String,
    log_filter: String,
    launch_rx: std::sync::mpsc::Receiver<(Result<String, String>, bool)>,
    launch_tx: std::sync::mpsc::Sender<(Result<String, String>, bool)>,
    game_busy: bool,
    last_busy_poll: std::time::Instant,
    locale: i18n::Locale,
    discord: discord::DiscordPresence,
    session_start: Option<std::time::Instant>,
}

impl VodkaApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        install_fallback_fonts(&cc.egui_ctx);
        let mut fonts = egui::FontDefinitions::default();
        egui_phosphor::add_to_fonts(&mut fonts, egui_phosphor::Variant::Regular);
        cc.egui_ctx.set_fonts(fonts);

        let mut style = (*cc.egui_ctx.style()).clone();
        style.spacing.item_spacing = egui::vec2(10.0, 10.0);
        style.spacing.button_padding = egui::vec2(12.0, 7.0);
        cc.egui_ctx.set_style(style);

        let cfg = LauncherConfig::load();
        let init_lang = cfg.env_overrides.get("LARP_LANGUAGE").map(|s| s.as_str()).unwrap_or("auto").to_string();
        let locale = i18n::Locale::load(&init_lang);
        let ready_txt = locale.get("launcher.ready", "Ready");
        let (launch_tx, launch_rx) = std::sync::mpsc::channel();
        let game_busy = proton::is_game_busy();
        let mut app = Self {
            cfg,
            tab: Tab::Play,
            section: Section::Display,
            last_ini_mtime: None,
            last_ini_poll: std::time::Instant::now(),
            status: ready_txt,
            search: String::new(),
            sys: SysInfo::detect(),
            log_text: String::new(),
            log_filter: String::new(),
            launch_rx,
            launch_tx,
            game_busy,
            last_busy_poll: std::time::Instant::now(),
            locale,
            discord: discord::DiscordPresence::new(None),
            session_start: if game_busy { Some(std::time::Instant::now()) } else { None },
        };
        app.reload_latest_log();
        app
    }

    fn sync_from_settings_ini(&mut self) {
        if !self.cfg.vodka_dir.is_empty() {
            let ini = vodka_linux_launcher::settings_ini::settings_ini_path(&self.cfg.vodka_dir);
            let _ = vodka_linux_launcher::settings_ini::import_from_ini(&ini, &mut self.cfg.env_overrides);
            let _ = self.cfg.save_to(&LauncherConfig::config_path());
        }
    }

    fn reload_latest_log(&mut self) {
        let logs_dir = Path::new(&self.cfg.vodka_dir).join("logs");
        let latest = std::fs::read_dir(&logs_dir)
            .ok()
            .into_iter()
            .flatten()
            .flatten()
            .filter(|e| e.path().extension().and_then(|x| x.to_str()) == Some("log"))
            .max_by_key(|e| e.metadata().and_then(|m| m.modified()).ok());
        self.log_text = match latest {
            Some(entry) => std::fs::read_to_string(entry.path()).unwrap_or_default(),
            None => "No logs yet.".into(),
        };
    }

    fn is_ready(&self) -> bool {
        Path::new(&self.cfg.vodka_dir).join("vodka.exe").is_file()
            && Path::new(&self.cfg.game_dir).join("game_scarlett_master.exe").is_file()
            && Path::new(&self.cfg.proton_bin).is_file()
    }

    fn card<R>(ui: &mut egui::Ui, pal: Palette, add_contents: impl FnOnce(&mut egui::Ui) -> R) -> R {
        egui::Frame::new()
            .fill(c32(pal.card))
            .stroke(egui::Stroke::new(1.0_f32, c32(pal.border)))
            .corner_radius(egui::CornerRadius::same(10))
            .inner_margin(egui::Margin::same(16))
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                add_contents(ui)
            })
            .inner
    }
}

fn install_fallback_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    let candidates = [
        ("cjk_fallback", "/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc"),
        ("cjk_serif_fallback", "/usr/share/fonts/noto-cjk/NotoSerifCJK-Light.ttc"),
        ("arabic_fallback", "/usr/share/fonts/noto/NotoSansArabic-Regular.ttf"),
    ];
    let mut loaded_any = false;
    for (name, path) in candidates {
        if let Ok(bytes) = std::fs::read(path) {
            fonts.font_data.insert(name.to_owned(), egui::FontData::from_owned(bytes).into());
            if let Some(fam) = fonts.families.get_mut(&egui::FontFamily::Proportional) {
                fam.push(name.to_owned());
            }
            if let Some(fam) = fonts.families.get_mut(&egui::FontFamily::Monospace) {
                fam.push(name.to_owned());
            }
            loaded_any = true;
        }
    }
    if loaded_any {
        ctx.set_fonts(fonts);
    }
}

fn draw_vodka_logo(ui: &mut egui::Ui, size: f32) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(size, size), egui::Sense::hover());
    let p = ui.painter();
    let bg = egui::Color32::from_rgb(255, 112, 24);
    let fg = egui::Color32::from_rgb(17, 17, 20);
    p.rect_filled(rect, size * 0.22, bg);
    let pt = |x: f32, y: f32| egui::pos2(rect.left() + rect.width() * x, rect.top() + rect.height() * y);
    let outer = vec![
        pt(0.20, 0.24), pt(0.37, 0.24), pt(0.50, 0.63),
        pt(0.63, 0.24), pt(0.80, 0.24), pt(0.57, 0.80), pt(0.43, 0.80),
    ];
    p.add(egui::Shape::convex_polygon(outer, fg, egui::Stroke::NONE));
    let inner = vec![pt(0.41, 0.24), pt(0.50, 0.50), pt(0.59, 0.24)];
    p.add(egui::Shape::convex_polygon(inner, bg, egui::Stroke::NONE));
}

impl eframe::App for VodkaApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.last_ini_poll.elapsed() >= std::time::Duration::from_secs(1) {
            self.last_ini_poll = std::time::Instant::now();
            let ini_p = vodka_linux_launcher::settings_ini::settings_ini_path(&self.cfg.vodka_dir);
            let cur_mtime = vodka_linux_launcher::settings_ini::ini_mtime(&ini_p);
            if cur_mtime.is_some() && cur_mtime != self.last_ini_mtime {
                if let Ok(n) = vodka_linux_launcher::settings_ini::import_from_ini(&ini_p, &mut self.cfg.env_overrides) {
                    self.last_ini_mtime = cur_mtime;
                    if n > 0 {
                        let _ = self.cfg.save();
                        self.status = format!("settings.ini synced ({n} keys)");
                    }
                }
            }
        }
        while let Ok((res, busy)) = self.launch_rx.try_recv() {
            self.game_busy = busy;
            match res {
                Ok(m) if m == "__DONE__" => {
                    self.status = self.locale.get("launcher.ready", "Ready");
                    self.sync_from_settings_ini();
                    self.reload_latest_log();
                }
                Ok(m) => self.status = m,
                Err(e) => self.status = e,
            }
        }
        if self.last_busy_poll.elapsed() >= std::time::Duration::from_millis(500) {
            let now_busy = proton::is_game_busy();
            if self.game_busy && !now_busy {
                self.status = self.locale.get("launcher.ready", "Ready");
                self.sync_from_settings_ini();
            }
            if now_busy {
                if self.session_start.is_none() {
                    self.session_start = Some(std::time::Instant::now());
                    self.cfg.last_played_epoch = Some(playtime::now_epoch());
                    let _ = self.cfg.save_to(&LauncherConfig::config_path());
                }
            } else if let Some(start) = self.session_start.take() {
                self.cfg.total_playtime_secs = self.cfg.total_playtime_secs.saturating_add(start.elapsed().as_secs());
                self.cfg.last_played_epoch = Some(playtime::now_epoch());
                let _ = self.cfg.save_to(&LauncherConfig::config_path());
            }
            self.game_busy = now_busy;
            let discord_on = self.cfg.env_overrides.get("VODKA_DISCORD_RPC").map(|s| s != "0" && s != "off" && s != "false").unwrap_or(true);
            self.discord.sync(self.game_busy && discord_on, "Playing on Linux", "VODKA · Proton");
            self.last_busy_poll = std::time::Instant::now();
        }
        if self.game_busy {
            ctx.request_repaint_after(std::time::Duration::from_millis(500));
        }

        let pal = self.cfg.theme.palette();
        apply_theme(ctx, pal);
        let ready = self.is_ready();

        egui::SidePanel::left("sidebar")
            .resizable(false)
            .exact_width(220.0)
            .frame(egui::Frame::new().fill(c32(pal.sidebar)).inner_margin(egui::Margin::same(18)))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    draw_vodka_logo(ui, 28.0);
                    ui.add_space(6.0);
                    ui.label(egui::RichText::new("VODKA").size(28.0).strong().color(c32(pal.text)));
                });
                egui::Frame::new()
                    .fill(c32(pal.accent))
                    .corner_radius(egui::CornerRadius::same(4))
                    .inner_margin(egui::Margin::symmetric(8, 2))
                    .show(ui, |ui| {
                        ui.label(egui::RichText::new("LINUX NATIVE").size(10.0).strong().color(egui::Color32::WHITE));
                    });
                ui.add_space(22.0);

                let nav_items = [
                    (Tab::Play, icons::PLAY, self.locale.get("launcher.play", "Play")),
                    (Tab::Settings, icons::SLIDERS_HORIZONTAL, self.locale.get("menu.title", "Settings")),
                    (Tab::Saves, icons::FOLDER, self.locale.get("launcher.saves", "Saves")),
                    (Tab::System, icons::SHIELD_CHECK, self.locale.get("launcher.system", "System")),
                    (Tab::Logs, icons::TERMINAL_WINDOW, self.locale.get("launcher.logs", "Logs")),
                ];

                for (t, ico, label) in nav_items {
                    let active = self.tab == t;
                    let fill = if active { c32(pal.card) } else { egui::Color32::TRANSPARENT };
                    let txt_col = if active { c32(pal.text) } else { c32(pal.text_dim) };

                    let btn = egui::Button::new(
                        egui::RichText::new(format!("{ico}   {label}")).size(14.5).color(txt_col),
                    )
                    .fill(fill)
                    .stroke(if active { egui::Stroke::new(1.0_f32, c32(pal.border)) } else { egui::Stroke::NONE })
                    .min_size(egui::vec2(ui.available_width(), 38.0));

                    if ui.add(btn).clicked() {
                        self.tab = t;
                        if t == Tab::Logs {
                            self.reload_latest_log();
                        }
                    }
                }
            });

        egui::TopBottomPanel::bottom("footer")
            .exact_height(64.0)
            .frame(egui::Frame::new().fill(c32(pal.sidebar)).stroke(egui::Stroke::new(1.0_f32, c32(pal.border))).inner_margin(egui::Margin::symmetric(20, 12)))
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    let dot = if ready { OK_GREEN } else { WARN_AMBER };
                    let (dot_rect, _) = ui.allocate_exact_size(egui::vec2(10.0, 10.0), egui::Sense::hover());
                    ui.painter().circle_filled(dot_rect.center(), 4.5, dot);
                    ui.label(egui::RichText::new(&self.status).size(13.0).color(c32(pal.text_dim)));

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let can_launch = ready && !self.game_busy;
                        let play_lbl = if self.game_busy {
                            self.locale.get("launcher.running", "Running...")
                        } else {
                            self.locale.get("launcher.play", "Play")
                        };
                        let play_btn = egui::Button::new(
                            egui::RichText::new(format!("{}  {play_lbl}", icons::PLAY)).size(15.0).strong().color(egui::Color32::WHITE),
                        )
                        .fill(if can_launch { c32(pal.accent) } else { c32(pal.border) })
                        .min_size(egui::vec2(120.0, 38.0));
                        if ui.add_enabled(can_launch, play_btn).clicked() {
                            self.game_busy = true;
                            self.status = self.locale.get("launcher.launching", "Launching Vodka...");
                            let tx = self.launch_tx.clone();
                            let ctx_rep = ctx.clone();
                            let started = proton::launch_vodka_async(self.cfg.clone(), false, move |res, busy| {
                                let _ = tx.send((res, busy));
                                ctx_rep.request_repaint();
                            });
                            if !started {
                                self.status = self.locale.get("launcher.already_running", "Vodka is already running.");
                            }
                        }

                        let prep_lbl = self.locale.get("launcher.prepare_shaders", "Prepare Shaders");
                        let prep_btn = egui::Button::new(
                            egui::RichText::new(format!("{}  {prep_lbl}", icons::WRENCH)).size(13.5).color(c32(pal.text)),
                        )
                        .min_size(egui::vec2(150.0, 38.0));
                        if ui.add_enabled(can_launch, prep_btn).clicked() {
                            self.game_busy = true;
                            self.status = self.locale.get("launcher.launching", "Launching Vodka...");
                            let tx = self.launch_tx.clone();
                            let ctx_rep = ctx.clone();
                            let started = proton::launch_vodka_async(self.cfg.clone(), true, move |res, busy| {
                                let _ = tx.send((res, busy));
                                ctx_rep.request_repaint();
                            });
                            if !started {
                                self.status = self.locale.get("launcher.already_running", "Vodka is already running.");
                            }
                        }
                    });
                });
            });

        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(c32(pal.bg)).inner_margin(egui::Margin::same(26)))
            .show(ctx, |ui| {
                match self.tab {
                    Tab::Play => self.ui_play(ui, pal),
                    Tab::Settings => self.ui_settings(ui, pal),
                    Tab::Saves => self.ui_saves(ui, pal),
                    Tab::System => self.ui_system(ui, pal),
                    Tab::Logs => self.ui_logs(ui, pal),
                }
            });
    }
}

impl VodkaApp {
    fn ui_play(&mut self, ui: &mut egui::Ui, pal: Palette) {
        ui.label(egui::RichText::new(self.locale.get("launcher.setup_title", "Set up VODKA")).size(26.0).strong().color(c32(pal.text)));
        ui.label(egui::RichText::new(self.locale.get("launcher.setup_subtitle", "Native Linux paths are automatically mapped to Z: for Proton.")).size(13.0).color(c32(pal.text_dim)));
        ui.add_space(14.0);

        let browse = self.locale.get("launcher.browse", "Browse");
        egui::ScrollArea::vertical().show(ui, |ui| {
            let is_es = self
                .cfg
                .env_overrides
                .get("LARP_LANGUAGE")
                .map(|s| s.to_ascii_lowercase().starts_with("es"))
                .unwrap_or(false);
            let live_secs = self.cfg.total_playtime_secs
                + self.session_start.map(|s| s.elapsed().as_secs()).unwrap_or(0);
            let pt_lbl = self.locale.get("launcher.total_playtime", "Total playtime");
            let lp_lbl = self.locale.get("launcher.last_played", "Last played");
            let pt_val = playtime::format_playtime(live_secs, is_es);
            let lp_val = if self.game_busy {
                if is_es { "Jugando ahora".to_string() } else { "Playing now".to_string() }
            } else {
                playtime::format_last_played(self.cfg.last_played_epoch, is_es)
            };
            Self::card(ui, pal, |ui| {
                ui.columns(2, |cols| {
                    cols[0].label(egui::RichText::new(pt_lbl).size(12.0).color(c32(pal.text_dim)));
                    cols[0].label(egui::RichText::new(pt_val).size(18.0).strong().color(c32(pal.text)));
                    cols[1].label(egui::RichText::new(lp_lbl).size(12.0).color(c32(pal.text_dim)));
                    cols[1].label(egui::RichText::new(lp_val).size(18.0).strong().color(c32(pal.accent)));
                });
            });
            ui.add_space(10.0);
            Self::card(ui, pal, |ui| {
                ui.label(egui::RichText::new(self.locale.get("launcher.vodka_folder", "1. VODKA core folder (vodka.exe)")).strong().size(14.5).color(c32(pal.text)));
                ui.horizontal(|ui| {
                    let w = (ui.available_width() - 120.0).max(200.0);
                    if ui.add_sized([w, 32.0], egui::TextEdit::singleline(&mut self.cfg.vodka_dir).vertical_align(egui::Align::Center).margin(egui::Margin::symmetric(10, 6))).changed() {
                        let _ = self.cfg.save();
                    }
                    if ui.button(format!("{} {browse}", icons::FOLDER_OPEN)).clicked() {
                        if let Some(p) = rfd::FileDialog::new().pick_folder() {
                            self.cfg.vodka_dir = p.to_string_lossy().into_owned();
                            let _ = self.cfg.save();
                        }
                    }
                });
            });
            ui.add_space(8.0);
            Self::card(ui, pal, |ui| {
                ui.label(egui::RichText::new(self.locale.get("launcher.game_folder", "2. Game folder (game_scarlett_master.exe)")).strong().size(14.5).color(c32(pal.text)));
                ui.horizontal(|ui| {
                    let w = (ui.available_width() - 120.0).max(200.0);
                    if ui.add_sized([w, 32.0], egui::TextEdit::singleline(&mut self.cfg.game_dir).vertical_align(egui::Align::Center).margin(egui::Margin::symmetric(10, 6))).changed() {
                        let _ = self.cfg.save();
                    }
                    if ui.button(format!("{} {browse}", icons::FOLDER_OPEN)).clicked() {
                        if let Some(p) = rfd::FileDialog::new().pick_folder() {
                            self.cfg.game_dir = p.to_string_lossy().into_owned();
                            let _ = self.cfg.save();
                        }
                    }
                });
            });
            ui.add_space(8.0);
            Self::card(ui, pal, |ui| {
                ui.label(egui::RichText::new(self.locale.get("launcher.proton_bin", "3. Proton executable")).strong().size(14.5).color(c32(pal.text)));
                ui.horizontal(|ui| {
                    let w = (ui.available_width() - 120.0).max(200.0);
                    if ui.add_sized([w, 32.0], egui::TextEdit::singleline(&mut self.cfg.proton_bin).vertical_align(egui::Align::Center).margin(egui::Margin::symmetric(10, 6))).changed() {
                        let _ = self.cfg.save();
                    }
                    if ui.button(format!("{} {browse}", icons::FOLDER_OPEN)).clicked() {
                        if let Some(p) = rfd::FileDialog::new().pick_file() {
                            self.cfg.proton_bin = p.to_string_lossy().into_owned();
                            let _ = self.cfg.save();
                        }
                    }
                });
            });
            ui.add_space(8.0);
            Self::card(ui, pal, |ui| {
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new(self.locale.get("look.console.label", "Console Profile")).strong().size(14.5).color(c32(pal.text)));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        for prof in ["series-x", "series-s"] {
                            let sel = self.cfg.console_profile == prof;
                            if ui.selectable_label(sel, prof).clicked() {
                                self.cfg.console_profile = prof.into();
                                let _ = self.cfg.save();
                            }
                        }
                    });
                });
                ui.separator();
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new(self.locale.get("launcher.lazy_pipelines", "Lazy Pipeline Compilation")).size(13.5).color(c32(pal.text)));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if toggle_switch(ui, &mut self.cfg.lazy_pipelines, pal).changed() {
                            let _ = self.cfg.save();
                        }
                    });
                });
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new(self.locale.get("launcher.no_hold", "Release Menu Input Hold (LARP_NO_HOLD)")).size(13.5).color(c32(pal.text)));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if toggle_switch(ui, &mut self.cfg.no_hold, pal).changed() {
                            let _ = self.cfg.save();
                        }
                    });
                });
            });
        });
    }

    fn ui_settings(&mut self, ui: &mut egui::Ui, pal: Palette) {
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new(self.locale.get("menu.title", "Settings")).size(26.0).strong().color(c32(pal.text)));
            ui.add_space(12.0);
            let changed_count = self.cfg.env_overrides.len();
            let changed_lbl = self.locale.get("launcher.changed", "Changed");
            egui::Frame::new()
                .fill(c32(pal.card))
                .stroke(egui::Stroke::new(1.0_f32, c32(pal.border)))
                .corner_radius(egui::CornerRadius::same(12))
                .inner_margin(egui::Margin::symmetric(10, 4))
                .show(ui, |ui| {
                    ui.label(egui::RichText::new(format!("{changed_lbl} {changed_count}")).color(if changed_count > 0 { c32(pal.accent) } else { c32(pal.text_dim) }).size(12.0));
                });
            if ui.button(format!("{}  {}", icons::ARROW_COUNTER_CLOCKWISE, self.locale.get("look.foot.reset_default", "Reset section"))).clicked() {
                let sec = self.section;
                for s in SETTINGS.iter().filter(|s| s.section == sec) {
                    self.cfg.env_overrides.remove(s.env_key);
                }
                let _ = self.cfg.save();
            }
        });

        ui.add_space(8.0);
        let search_hint = self.locale.get("launcher.search", "Search settings...");
        ui.add_sized(
            [ui.available_width(), 34.0],
            egui::TextEdit::singleline(&mut self.search)
                .hint_text(format!("{}  {search_hint}", icons::MAGNIFYING_GLASS))
                .vertical_align(egui::Align::Center)
                .margin(egui::Margin::symmetric(12, 7)),
        );
        ui.add_space(12.0);

        let query = self.search.trim().to_lowercase();
        let mut dirty = false;

        egui::SidePanel::left("settings_sections")
            .resizable(false)
            .exact_width(210.0)
            .frame(egui::Frame::new().fill(c32(pal.bg)).inner_margin(egui::Margin { left: 0, right: 16, top: 2, bottom: 2 }))
            .show_inside(ui, |ui| {
                egui::ScrollArea::vertical().id_salt("sec_nav").show(ui, |ui| {
                    for sec in Section::ALL {
                        let active = self.section == sec && query.is_empty();
                        let sec_label = self.locale.get(sec.locale_key(), sec.fallback_label());
                        let btn = egui::Button::new(
                            egui::RichText::new(sec_label)
                                .size(13.5)
                                .color(if active { c32(pal.text) } else { c32(pal.text_dim) }),
                        )
                        .fill(if active { c32(pal.card) } else { egui::Color32::TRANSPARENT })
                        .stroke(if active { egui::Stroke::new(1.0_f32, c32(pal.border)) } else { egui::Stroke::NONE })
                        .min_size(egui::vec2(ui.available_width(), 34.0));
                        if ui.add(btn).clicked() {
                            self.section = sec;
                            self.search.clear();
                        }
                    }
                });
            });

        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(c32(pal.bg)).inner_margin(egui::Margin { left: 8, right: 0, top: 2, bottom: 2 }))
            .show_inside(ui, |ui| {
                egui::ScrollArea::vertical().id_salt("settings_list").show(ui, |ui| {
                    if self.section == Section::GameLauncher && query.is_empty() {
                        ui.add_space(6.0);
                        ui.horizontal(|ui| {
                            ui.vertical(|ui| {
                                ui.label(egui::RichText::new(self.locale.get("launcher.color_theme", "Color Theme")).strong().size(14.0).color(c32(pal.text)));
                                ui.label(egui::RichText::new(self.locale.get("launcher.color_theme_desc", "Visual palette for the Linux launcher.")).size(12.0).color(c32(pal.text_dim)));
                            });
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                ui.horizontal_wrapped(|ui| {
                                    for t in Theme::ALL.iter() {
                                        if ui.selectable_label(self.cfg.theme == *t, t.name()).clicked() {
                                            self.cfg.theme = *t;
                                            let _ = self.cfg.save();
                                        }
                                    }
                                });
                            });
                        });
                        ui.add_space(6.0);
                        ui.separator();
                    }

                    for def in SETTINGS {
                        let mut title = self.locale.get(def.label_key, def.title);
                    if def.env_key == "LARP_LANGUAGE" {
                        let cur_lang = self.cfg.env_overrides.get("LARP_LANGUAGE").map(|s| s.to_ascii_lowercase()).unwrap_or_default();
                        let non_latin_lang = ["ru", "zh", "ar", "ja", "ko", "uk"].iter().any(|p| cur_lang.starts_with(p));
                        if non_latin_lang && !title.contains("Language") {
                            title.push_str(" / Language");
                        }
                    }
                        let desc = self.locale.get(def.about_key, def.desc);
                        let matches = if query.is_empty() {
                            def.section == self.section
                        } else {
                            title.to_lowercase().contains(&query)
                                || desc.to_lowercase().contains(&query)
                                || def.env_key.to_lowercase().contains(&query)
                        };
                        if !matches {
                            continue;
                        }

                        let current = self
                            .cfg
                            .env_overrides
                            .get(def.env_key)
                            .map(|s| s.as_str())
                            .unwrap_or(def.default_val)
                            .to_string();

                        ui.add_space(6.0);
                        ui.horizontal(|ui| {
                            let ctrl_w = match def.control {
                                Control::Toggle => 60.0,
                                Control::Text(_) => 170.0,
                                Control::Dropdown(_) => 210.0,
                                Control::Segmented(_) => 260.0,
                            };
                            let text_w = (ui.available_width() - ctrl_w - 16.0).max(200.0);

                            ui.allocate_ui_with_layout(egui::vec2(text_w, 0.0), egui::Layout::top_down(egui::Align::LEFT), |ui| {
                                ui.label(egui::RichText::new(&title).strong().size(14.0).color(c32(pal.text)));
                                ui.add(egui::Label::new(egui::RichText::new(&desc).size(12.0).color(c32(pal.text_dim))).wrap());
                            });

                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                match def.control {
                                    Control::Toggle => {
                                        let mut on = current == "1" || current == "on" || current == "true";
                                        if toggle_switch(ui, &mut on, pal).changed() {
                                            let new_val = if on { "1" } else { "0" };
                                            if new_val == def.default_val {
                                                self.cfg.env_overrides.remove(def.env_key);
                                            } else {
                                                self.cfg.env_overrides.insert(def.env_key.into(), new_val.into());
                                            }
                                            dirty = true;
                                        }
                                    }
                                    Control::Segmented(opts) => {
                                        egui::Frame::new()
                                            .fill(c32(pal.card))
                                            .stroke(egui::Stroke::new(1.0_f32, c32(pal.border)))
                                            .corner_radius(egui::CornerRadius::same(7))
                                            .inner_margin(egui::Margin::same(3))
                                            .show(ui, |ui| {
                                                ui.horizontal(|ui| {
                                                    ui.spacing_mut().item_spacing.x = 3.0;
                                                    for &opt in opts {
                                                        let label = self.locale.choice(opt);
                                                        let sel = current == opt;
                                                        if ui.selectable_label(sel, label).clicked() {
                                                            if opt == def.default_val {
                                                                self.cfg.env_overrides.remove(def.env_key);
                                                            } else {
                                                                self.cfg.env_overrides.insert(def.env_key.into(), opt.into());
                                                            }
                                                            dirty = true;
                                                        }
                                                    }
                                                });
                                            });
                                    }
                                    Control::Dropdown(opts) => {
                                        let selected_text = self.locale.choice(&current);
                                        egui::ComboBox::from_id_salt(def.env_key)
                                            .width(190.0)
                                            .selected_text(selected_text)
                                            .show_ui(ui, |ui| {
                                                for &opt in opts {
                                                    let label = self.locale.choice(opt);
                                                    if ui.selectable_label(current == opt, label).clicked() {
                                                        if opt == def.default_val {
                                                            self.cfg.env_overrides.remove(def.env_key);
                                                        } else {
                                                            self.cfg.env_overrides.insert(def.env_key.into(), opt.into());
                                                        }
                                                        dirty = true;
                                                    }
                                                }
                                            });
                                    }
                                    Control::Text(hint) => {
                                        let mut val = current;
                                        if ui.add_sized([155.0, 30.0], egui::TextEdit::singleline(&mut val).hint_text(hint).vertical_align(egui::Align::Center).margin(egui::Margin::symmetric(8, 5))).changed() {
                                            if val.trim().is_empty() || val == def.default_val {
                                                self.cfg.env_overrides.remove(def.env_key);
                                            } else {
                                                self.cfg.env_overrides.insert(def.env_key.into(), val);
                                            }
                                            dirty = true;
                                        }
                                    }
                                }
                            });
                        });
                        ui.add_space(6.0);
                        ui.separator();
                    }
                });
            });

        if dirty {
            let lang = self.cfg.env_overrides.get("LARP_LANGUAGE").map(|s| s.as_str()).unwrap_or("auto");
            self.locale = i18n::Locale::load(lang);
            self.status = self.locale.get("launcher.ready", "Ready");
            let _ = self.cfg.save();
        }
    }

    fn ui_saves(&mut self, ui: &mut egui::Ui, pal: Palette) {
        ui.label(egui::RichText::new(self.locale.get("launcher.saves", "Saves")).size(26.0).strong().color(c32(pal.text)));
        ui.add_space(12.0);
        let data_dir = Path::new(&self.cfg.vodka_dir).join("data");
        Self::card(ui, pal, |ui| {
            ui.label(egui::RichText::new("data/").strong().size(14.5).color(c32(pal.text)));
            ui.label(egui::RichText::new(data_dir.to_string_lossy()).color(c32(pal.text_dim)));
            if ui.button(format!("{} {}", icons::FOLDER_OPEN, self.locale.get("launcher.open_folder", "Open folder"))).clicked() {
                let _ = std::process::Command::new("xdg-open").arg(&data_dir).spawn();
            }
        });
    }

    fn ui_system(&mut self, ui: &mut egui::Ui, pal: Palette) {
        ui.label(egui::RichText::new(self.locale.get("launcher.system", "System")).size(26.0).strong().color(c32(pal.text)));
        ui.add_space(12.0);
        Self::card(ui, pal, |ui| {
            ui.label(egui::RichText::new(format!("GPU: {}", self.sys.gpu)).strong().size(14.5).color(c32(pal.text)));
            ui.label(egui::RichText::new(format!("CPU: {}", self.sys.cpu)).size(13.0).color(c32(pal.text_dim)));
            ui.label(egui::RichText::new(format!("RAM: {}  |  Kernel: {}", self.sys.ram_gb, self.sys.kernel)).size(13.0).color(c32(pal.text_dim)));
            ui.add_space(6.0);
            ui.label(egui::RichText::new("Mesa RADV + VKD3D_FEATURE_LEVEL=12_1").color(OK_GREEN).size(12.5));
        });
        ui.add_space(14.0);
        let rt_title = self.locale.get("runtimes.title", "Runtimes");
        let rt_verified = self.locale.get("runtimes.verified", "Verified");
        let rt_install = self.locale.get("runtimes.install", "Install");
        ui.label(egui::RichText::new(rt_title).size(20.0).strong().color(c32(pal.text)));
        ui.add_space(6.0);
        egui::ScrollArea::vertical().id_salt("runtimes_scroll").show(ui, |ui| {
            for item in runtimes::RUNTIMES {
                let ok = runtimes::is_installed(&self.cfg.vodka_dir, item);
                let desc = self.locale.get(item.desc_key, item.desc_fallback);
                Self::card(ui, pal, |ui| {
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.label(egui::RichText::new(item.name).strong().size(14.0).color(c32(pal.text)));
                            ui.label(egui::RichText::new(desc).size(12.0).color(c32(pal.text_dim)));
                        });
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ok {
                                ui.label(egui::RichText::new(&rt_verified).strong().color(OK_GREEN));
                            } else if ui.button(&rt_install).clicked() {
                                let vdir = self.cfg.vodka_dir.clone();
                                let tx = self.launch_tx.clone();
                                let rt = *item;
                                self.status = format!("Installing {}...", rt.name);
                                std::thread::spawn(move || {
                                    let res = runtimes::install_runtime(&vdir, rt);
                                    let _ = tx.send((res, false));
                                });
                            }
                        });
                    });
                });
                ui.add_space(6.0);
            }
        });
    }

    fn ui_logs(&mut self, ui: &mut egui::Ui, pal: Palette) {
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new(self.locale.get("launcher.logs", "Logs")).size(26.0).strong().color(c32(pal.text)));
            if ui.button(format!("{} {}", icons::ARROW_COUNTER_CLOCKWISE, self.locale.get("launcher.reload", "Reload"))).clicked() {
                self.reload_latest_log();
            }
            if ui.button(format!("{} {}", icons::FOLDER_OPEN, self.locale.get("launcher.open_logs", "Open Logs Folder"))).clicked() {
                let logs_dir = Path::new(&self.cfg.vodka_dir).join("logs");
                let _ = std::process::Command::new("xdg-open").arg(logs_dir).spawn();
            }
        });
        ui.add_space(8.0);
        ui.add_sized([ui.available_width(), 32.0], egui::TextEdit::singleline(&mut self.log_filter).hint_text(self.locale.get("launcher.filter_logs", "Filter lines...")).vertical_align(egui::Align::Center).margin(egui::Margin::symmetric(10, 6)));
        ui.add_space(8.0);
        let filter = self.log_filter.to_lowercase();
        Self::card(ui, pal, |ui| {
            egui::ScrollArea::vertical().stick_to_bottom(true).show(ui, |ui| {
                for line in self.log_text.lines() {
                    if filter.is_empty() || line.to_lowercase().contains(&filter) {
                        ui.label(egui::RichText::new(line).monospace().size(12.0).color(c32(pal.text_dim)));
                    }
                }
            });
        });
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1180.0, 760.0])
            .with_min_inner_size([1050.0, 680.0])
            .with_title("VODKA Linux Launcher"),
        ..Default::default()
    };
    eframe::run_native(
        "VODKA Linux Launcher",
        options,
        Box::new(|cc| Ok(Box::new(VodkaApp::new(cc)))),
    )
}
