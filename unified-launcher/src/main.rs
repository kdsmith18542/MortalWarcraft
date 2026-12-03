mod client_patch;
mod launch;
mod profile;
mod settings;
mod shop;
mod update;

use std::process::Child;
use std::sync::mpsc::{channel, Receiver};
use std::time::{Duration, Instant};

use eframe::egui;
use settings::{has_client, Settings};

enum UpdateMsg {
    Progress(String),
    Done(String),
    Error(String),
}

struct App {
    settings: Settings,
    status: String,
    error: Option<String>,
    rx: Option<Receiver<UpdateMsg>>,
    updating: bool,
    ctx: egui::Context,
    profile: Option<profile::Profile>,
    shop: Option<shop::ShopView>,
    shop_cooldown: Option<Instant>,
    survivor_child: Option<Child>,
}

impl App {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let mut visuals = egui::Visuals::dark();
        // Mortal theme: obsidian panels, gold accents (mirrors the Atlas/site).
        visuals.panel_fill = egui::Color32::from_rgb(10, 10, 15);
        visuals.window_fill = egui::Color32::from_rgb(16, 16, 24);
        visuals.faint_bg_color = egui::Color32::from_rgb(21, 21, 31);
        visuals.extreme_bg_color = egui::Color32::from_rgb(7, 7, 12);
        visuals.widgets.noninteractive.bg_fill = egui::Color32::from_rgb(21, 21, 31);
        visuals.widgets.inactive.bg_fill = egui::Color32::from_rgb(26, 26, 38);
        visuals.widgets.hovered.bg_fill = egui::Color32::from_rgb(38, 32, 22);
        visuals.widgets.active.bg_fill = egui::Color32::from_rgb(58, 44, 20);
        visuals.selection.bg_fill = egui::Color32::from_rgb(90, 68, 28);
        visuals.hyperlink_color = egui::Color32::from_rgb(232, 182, 76);
        cc.egui_ctx.set_visuals(visuals);
        Self {
            settings: Settings::load(),
            status: "Ready.".into(),
            error: None,
            rx: None,
            updating: false,
            ctx: cc.egui_ctx.clone(),
            profile: profile::Profile::load(),
            shop: None,
            shop_cooldown: None,
            survivor_child: None,
        }
    }

    fn save(&mut self) {
        match self.settings.save() {
            Ok(()) => self.status = format!("Saved {}", Settings::path().display()),
            Err(e) => self.error = Some(format!("save settings: {e}")),
        }
    }

    fn launch_mmo(&mut self) {
        let Some(client) = self.settings.mmo_path() else {
            self.error = Some("Set the 3.3.5a client folder first.".into());
            return;
        };
        match launch::launch_mmo(&client, &self.settings.realmlist) {
            Ok(child) => self.status = format!("MMO launched (pid {}).", child.id()),
            Err(e) => self.error = Some(format!("{e:#}")),
        }
    }

    fn launch_survivors(&mut self) {
        if let Some(p) = self.profile.clone() {
            if self.settings.sync_saves {
                match profile::pull(&self.settings.api_base, &p, &self.settings) {
                    Ok(true) => self.status = "Pulled cloud save.".into(),
                    Ok(false) => self.status = "No cloud save yet; using local.".into(),
                    Err(e) => self.error = Some(format!("cloud pull: {e:#}")),
                }
            }
        }
        match launch::launch_survivors(&self.settings) {
            Ok(child) => {
                self.status = format!("Survivors launched (pid {}).", child.id());
                self.survivor_child = Some(child);
            }
            Err(e) => self.error = Some(format!("{e:#}")),
        }
    }

    fn create_profile(&mut self) {
        if self.settings.api_base.trim().is_empty() {
            self.error = Some("Profile API URL is empty.".into());
            return;
        }
        match profile::create(&self.settings.api_base) {
            Ok(p) => {
                self.status = format!("Profile created: {}", p.id);
                self.profile = Some(p);
            }
            Err(e) => self.error = Some(format!("{e:#}")),
        }
    }

    fn push_save(&mut self) {
        let Some(p) = self.profile.clone() else {
            self.error = Some("Link a profile first.".into());
            return;
        };
        match profile::push(&self.settings.api_base, &p, &self.settings) {
            Ok(v) => self.status = format!("Cloud save v{v} written."),
            Err(e) => self.error = Some(format!("{e:#}")),
        }
    }

    fn pull_save(&mut self) {
        let Some(p) = self.profile.clone() else {
            self.error = Some("Link a profile first.".into());
            return;
        };
        match profile::pull(&self.settings.api_base, &p, &self.settings) {
            Ok(true) => self.status = "Cloud save pulled.".into(),
            Ok(false) => self.status = "No cloud save yet.".into(),
            Err(e) => self.error = Some(format!("{e:#}")),
        }
    }

    fn check_cloud(&mut self) {
        let Some(p) = self.profile.clone() else {
            self.error = Some("Link a profile first.".into());
            return;
        };
        match profile::cloud_status(&self.settings.api_base, &p) {
            Ok(s) => self.status = s,
            Err(e) => self.error = Some(format!("{e:#}")),
        }
    }

    fn check_client_patch(&mut self) {
        let Some(client) = self.settings.mmo_path() else {
            self.error = Some("Set the 3.3.5a client folder first.".into());
            return;
        };
        match client_patch::fetch(&self.settings.mmo_manifest) {
            Ok(m) => {
                let mut status = client_patch::status(&client, &m);
                if !m.notes.trim().is_empty() {
                    status.push_str(&format!(" ({})", m.notes.trim()));
                }
                self.status = status;
            }
            Err(e) => self.error = Some(format!("{e:#}")),
        }
    }

    fn install_client_patch(&mut self) {
        let Some(client) = self.settings.mmo_path() else {
            self.error = Some("Set the 3.3.5a client folder first.".into());
            return;
        };
        let result = (|| -> Result<String, anyhow::Error> {
            let m = client_patch::fetch(&self.settings.mmo_manifest)?;
            let bytes =
                client_patch::download(&m.addon_pack_url, m.addon_pack_size, &m.addon_pack_sha256)?;
            let n = client_patch::install_addon_pack(&client, &bytes, &m.version)?;
            if let (Some(url), Some(sha)) = (&m.patch_url, &m.patch_sha256) {
                let bytes = client_patch::download(url, m.patch_size.unwrap_or(0), sha)?;
                client_patch::install_patch_mpq(&client, &bytes)?;
            }
            let realmlist = self.settings.realmlist.trim();
            let realmlist = if realmlist.is_empty() {
                m.realmlist.as_str()
            } else {
                realmlist
            };
            launch::set_realmlist(&client, realmlist).ok();
            Ok(format!(
                "Installed {n} files (MortalUI {}). realmlist {realmlist}.",
                m.version
            ))
        })();
        match result {
            Ok(msg) => self.status = msg,
            Err(e) => self.error = Some(format!("{e:#}")),
        }
    }

    fn forget_profile(&mut self) {
        match profile::Profile::forget() {
            Ok(()) => {
                self.profile = None;
                self.shop = None;
                self.status = "Profile unlinked on this machine.".into();
            }
            Err(e) => self.error = Some(format!("{e:#}")),
        }
    }

    fn load_shop(&mut self) {
        let Some(p) = self.profile.clone() else {
            self.error = Some("Link a profile first.".into());
            return;
        };
        match shop::load(&self.settings.api_base, &p) {
            Ok(view) => {
                self.status = format!("Shop loaded · {} Mortal", view.balance);
                self.shop = Some(view);
            }
            Err(e) => self.error = Some(format!("{e:#}")),
        }
    }

    fn buy_item(&mut self, sku: String) {
        let Some(p) = self.profile.clone() else {
            self.error = Some("Link a profile first.".into());
            return;
        };
        self.shop_cooldown = Some(Instant::now());
        match shop::buy(&self.settings.api_base, &p, &sku) {
            Ok(ack) => {
                self.status = format!(
                    "Bought {} for {} Mortal · {} left.",
                    ack.name, ack.price, ack.balance
                );
                self.load_shop();
            }
            Err(e) => self.error = Some(format!("{e:#}")),
        }
    }

    fn poll_game_exit(&mut self) {
        let Some(child) = &mut self.survivor_child else {
            return;
        };
        match child.try_wait() {
            Ok(Some(_)) => {
                self.survivor_child = None;
                if let Some(p) = self.profile.clone() {
                    if self.settings.sync_saves {
                        match profile::push(&self.settings.api_base, &p, &self.settings) {
                            Ok(v) => self.status = format!("Game closed; cloud save v{v} written."),
                            Err(e) => self.error = Some(format!("cloud push: {e:#}")),
                        }
                    }
                }
            }
            Ok(None) => {}
            Err(e) => {
                self.survivor_child = None;
                self.error = Some(format!("wait game: {e}"));
            }
        }
    }

    fn check_updates(&mut self, install: bool) {
        if self.updating {
            return;
        }
        let manifest = self.settings.manifest.trim().to_string();
        let target = self.settings.survivors_path();
        if manifest.is_empty() {
            self.error = Some("Update manifest URL is empty.".into());
            return;
        }
        if target.as_os_str().is_empty() {
            self.error = Some("Set the Survivors binary path first.".into());
            return;
        }
        let (tx, rx) = channel();
        let ctx = self.ctx.clone();
        self.rx = Some(rx);
        self.updating = true;
        self.error = None;
        self.status = if install {
            "Updating Survivors...".into()
        } else {
            "Checking for updates...".into()
        };
        std::thread::spawn(move || {
            if !install {
                let msg = match update::fetch(&manifest) {
                    Ok(m) => match update::sha256_file(&target).ok() {
                        Some(local) if local == m.sha256 => {
                            format!("Up to date: {} ({})", m.version, m.built)
                        }
                        Some(_) => format!(
                            "Update available: {} ({} bytes, {}){}",
                            m.version,
                            m.size,
                            m.built,
                            if m.notes.trim().is_empty() {
                                String::new()
                            } else {
                                format!(" — {}", m.notes.trim())
                            }
                        ),
                        None => format!("No local build; available: {}", m.version),
                    },
                    Err(e) => format!("Update check failed: {e:#}"),
                };
                let _ = tx.send(UpdateMsg::Done(msg));
                ctx.request_repaint();
                return;
            }
            let mut progress = |line: String| {
                let _ = tx.send(UpdateMsg::Progress(line));
                ctx.request_repaint();
            };
            match update::update(&manifest, &target, &mut progress) {
                Ok(Some(m)) => {
                    let _ = tx.send(UpdateMsg::Done(format!("Installed {}", m.version)));
                }
                Ok(None) => {
                    let _ = tx.send(UpdateMsg::Done("Already up to date.".into()));
                }
                Err(e) => {
                    let _ = tx.send(UpdateMsg::Error(format!("{e:#}")));
                }
            }
            ctx.request_repaint();
        });
    }

    fn check_launcher_updates(&mut self, install: bool) {
        if self.updating {
            return;
        }
        let manifest = self.settings.launcher_manifest.trim().to_string();
        if manifest.is_empty() {
            self.error = Some("Launcher update manifest URL is empty.".into());
            return;
        }
        let (tx, rx) = channel();
        let ctx = self.ctx.clone();
        self.rx = Some(rx);
        self.updating = true;
        self.error = None;
        self.status = if install {
            "Updating launcher...".into()
        } else {
            "Checking for launcher updates...".into()
        };
        std::thread::spawn(move || {
            if !install {
                let msg = match update::fetch(&manifest) {
                    Ok(m) => match std::env::current_exe()
                        .ok()
                        .and_then(|exe| update::sha256_file(&exe).ok())
                    {
                        Some(local) if local == m.sha256 => {
                            format!("Launcher up to date: {} ({})", m.version, m.built)
                        }
                        Some(_) => format!("Launcher update available: {} ({})", m.version, m.built),
                        None => "Cannot read the running launcher binary.".into(),
                    },
                    Err(e) => format!("Launcher update check failed: {e:#}"),
                };
                let _ = tx.send(UpdateMsg::Done(msg));
                ctx.request_repaint();
                return;
            }
            let mut progress = |line: String| {
                let _ = tx.send(UpdateMsg::Progress(line));
                ctx.request_repaint();
            };
            match update::update_self(&manifest, &mut progress) {
                Ok(Some(m)) => {
                    let _ = tx.send(UpdateMsg::Done(format!(
                        "Installed launcher {}; restart to apply",
                        m.version
                    )));
                }
                Ok(None) => {
                    let _ = tx.send(UpdateMsg::Done("Launcher already up to date.".into()));
                }
                Err(e) => {
                    let _ = tx.send(UpdateMsg::Error(format!("{e:#}")));
                }
            }
            ctx.request_repaint();
        });
    }

    fn poll_updates(&mut self, ctx: &egui::Context) {
        let mut msgs = Vec::new();
        if let Some(rx) = &self.rx {
            while let Ok(msg) = rx.try_recv() {
                msgs.push(msg);
            }
        }
        for msg in msgs {
            match msg {
                UpdateMsg::Progress(s) => self.status = s,
                UpdateMsg::Done(s) => {
                    self.status = s;
                    self.updating = false;
                }
                UpdateMsg::Error(s) => {
                    self.error = Some(s);
                    self.updating = false;
                }
            }
        }
        if self.updating {
            ctx.request_repaint_after(Duration::from_millis(100));
        } else {
            self.rx = None;
        }
    }

    fn game_card(
        ui: &mut egui::Ui,
        title: &str,
        subtitle: &str,
        detected: bool,
        body: impl FnOnce(&mut egui::Ui),
    ) {
        egui::Frame::group(ui.style())
            .inner_margin(egui::Margin::same(14))
            .fill(egui::Color32::from_rgb(18, 18, 27))
            .stroke(egui::Stroke::new(
                1.0,
                egui::Color32::from_rgb(58, 48, 28),
            ))
            .corner_radius(egui::CornerRadius::same(10))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.heading(
                        egui::RichText::new(title)
                            .color(egui::Color32::from_rgb(232, 222, 192))
                            .size(16.0)
                            .strong(),
                    );
                    let (text, color) = if detected {
                        ("● ready", egui::Color32::from_rgb(114, 213, 114))
                    } else {
                        ("○ not configured", egui::Color32::from_rgb(255, 123, 114))
                    };
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.colored_label(color, text);
                    });
                });
                ui.label(
                    egui::RichText::new(subtitle)
                        .color(egui::Color32::from_rgb(140, 140, 155))
                        .small(),
                );
                ui.add_space(8.0);
                body(ui);
            });
    }

    fn path_row(ui: &mut egui::Ui, label: &str, value: &mut String) {
        ui.horizontal(|ui| {
            ui.label(label);
            ui.add(egui::TextEdit::singleline(value).desired_width(f32::INFINITY));
        });
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_updates(ctx);
        self.poll_game_exit();

        egui::TopBottomPanel::bottom("status").show(ctx, |ui| {
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                if let Some(err) = &self.error {
                    ui.colored_label(egui::Color32::from_rgb(255, 123, 114), err);
                } else {
                    ui.label(&self.status);
                }
            });
            ui.add_space(4.0);
        });

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading(
                    egui::RichText::new("MORTAL WARCRAFT")
                        .color(egui::Color32::from_rgb(232, 182, 76))
                        .size(22.0)
                        .strong(),
                );
            });
            ui.label(
                egui::RichText::new(
                    "One launcher for the 3.3.5a realm, Chronicle Realm, and Survivors of Azeroth.",
                )
                .color(egui::Color32::from_rgb(156, 163, 175))
                .small(),
            );
            ui.add_space(4.0);
            ui.separator();
            ui.add_space(6.0);
            egui::ScrollArea::vertical().show(ui, |ui| {
                let client = self.settings.mmo_path();
                let mmo_ready = client.as_ref().map(|p| has_client(p)).unwrap_or(false);
                Self::game_card(
                    ui,
                    "Mortal Warcraft Realm",
                    "Hardcore 3.3.5a · realmlist · patch · launch",
                    mmo_ready,
                    |ui| {
                        Self::path_row(ui, "Client folder", &mut self.settings.mmo_client);
                        ui.horizontal(|ui| {
                            ui.label("Realmlist");
                            ui.add(
                                egui::TextEdit::singleline(&mut self.settings.realmlist)
                                    .desired_width(260.0),
                            );
                        });
                        ui.horizontal(|ui| {
                            if ui.button("Set realmlist").clicked() {
                                match self.settings.mmo_path() {
                                    Some(p) => {
                                        match launch::set_realmlist(&p, &self.settings.realmlist) {
                                            Ok(()) => self.status = "Realmlist written.".into(),
                                            Err(e) => self.error = Some(format!("{e:#}")),
                                        }
                                    }
                                    None => {
                                        self.error =
                                            Some("Set the 3.3.5a client folder first.".into())
                                    }
                                }
                            }
                            if ui
                                .add_enabled(mmo_ready, egui::Button::new("Launch MMO"))
                                .clicked()
                            {
                                self.launch_mmo();
                            }
                        });
                        ui.horizontal(|ui| {
                            ui.label("Client patch");
                            if ui.small_button("Check").clicked() {
                                self.check_client_patch();
                            }
                            if ui.small_button("Patch client").clicked() {
                                self.install_client_patch();
                            }
                        });
                        Self::path_row(ui, "Patch manifest", &mut self.settings.mmo_manifest);
                    },
                );

                ui.add_space(10.0);
                let bin = self.settings.survivors_path();
                let survivors_ready = bin.is_file();
                Self::game_card(
                    ui,
                    "Survivors of Azeroth",
                    "Native Linux/Windows build · chunked sha256 updates",
                    survivors_ready,
                    |ui| {
                        Self::path_row(ui, "Client binary", &mut self.settings.survivors_bin);
                        Self::path_row(ui, "Game data (1.12)", &mut self.settings.wow_data);
                        Self::path_row(
                            ui,
                            "Terrain data (3.3.5a, optional)",
                            &mut self.settings.wow_data_335,
                        );
                        Self::path_row(ui, "Saves / state", &mut self.settings.survivors_state);
                        Self::path_row(ui, "Co-op relay", &mut self.settings.relay);
                        Self::path_row(ui, "Update manifest", &mut self.settings.manifest);
                        ui.horizontal(|ui| {
                            if ui
                                .add_enabled(!self.updating, egui::Button::new("Check updates"))
                                .clicked()
                            {
                                self.check_updates(false);
                            }
                            if ui
                                .add_enabled(!self.updating, egui::Button::new("Install / update"))
                                .clicked()
                            {
                                self.check_updates(true);
                            }
                            if ui
                                .add_enabled(survivors_ready, egui::Button::new("Launch Survivors"))
                                .clicked()
                            {
                                self.launch_survivors();
                            }
                        });
                    },
                );

                ui.add_space(10.0);
                let linked = self.profile.is_some();
                let local_files = profile::read_local(&self.settings).unwrap_or(0);
                Self::game_card(
                    ui,
                    "Profile & Saves",
                    "One Mortal profile for Solo Online, Online, and the Mortal Shop",
                    linked,
                    |ui| {
                        if let Some(p) = &self.profile {
                            ui.small(format!("Profile: {}", p.id));
                        } else {
                            ui.small("No profile linked on this machine.");
                        }
                        ui.small(format!("Local save files: {local_files}/2"));
                        ui.horizontal(|ui| {
                            if self.profile.is_none() {
                                if ui.button("Create profile").clicked() {
                                    self.create_profile();
                                }
                            } else {
                                if ui.button("Push save").clicked() {
                                    self.push_save();
                                }
                                if ui.button("Pull save").clicked() {
                                    self.pull_save();
                                }
                                if ui.button("Check cloud").clicked() {
                                    self.check_cloud();
                                }
                                if ui.button("Forget profile").clicked() {
                                    self.forget_profile();
                                }
                            }
                        });
                        ui.checkbox(
                            &mut self.settings.sync_saves,
                            "Sync saves on launch and exit",
                        );
                        Self::path_row(ui, "Profile API", &mut self.settings.api_base);
                    },
                );

                ui.add_space(10.0);
                let shop_linked = self.profile.is_some();
                Self::game_card(
                    ui,
                    "Mortal Shop",
                    "Preview · shared Mortal currency · cosmetic rewards",
                    shop_linked,
                    |ui| {
                        if !shop_linked {
                            ui.small("Create or link a profile to use the shop.");
                            return;
                        }
                        if let Some(view) = self.shop.clone() {
                            ui.horizontal(|ui| {
                                ui.small(format!("Balance: {} Mortal", view.balance));
                                if ui.small_button("Refresh").clicked() {
                                    self.load_shop();
                                }
                            });
                            let mut clicked = None;
                            for item in &view.items {
                                ui.add_space(6.0);
                                ui.horizontal(|ui| {
                                    ui.vertical(|ui| {
                                        ui.strong(&item.name);
                                        ui.small(format!("{} · {}", item.kind, item.description));
                                    });
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            if view.owned.contains(&item.sku) {
                                                ui.colored_label(
                                                    egui::Color32::from_rgb(114, 213, 114),
                                                    "Owned",
                                                );
                                            } else if ui
                                                .button(format!("{} Mortal", item.price))
                                                .clicked()
                                            {
                                                clicked = Some(item.sku.clone());
                                            }
                                        },
                                    );
                                });
                            }
                            if let Some(sku) = clicked {
                                let cooling = self
                                    .shop_cooldown
                                    .map(|t| t.elapsed() < Duration::from_millis(800))
                                    .unwrap_or(false);
                                if !cooling {
                                    self.buy_item(sku);
                                }
                            }
                            if view.items.is_empty() {
                                ui.small("No items in the catalog yet.");
                            }
                        } else {
                            ui.small("Load the catalog to see preview items.");
                            if ui.button("Load shop").clicked() {
                                self.load_shop();
                            }
                        }
                    },
                );

                ui.add_space(10.0);
                Self::game_card(
                    ui,
                    "Launcher",
                    "This program · transactional self-update, applied on next start",
                    true,
                    |ui| {
                        Self::path_row(
                            ui,
                            "Launcher manifest",
                            &mut self.settings.launcher_manifest,
                        );
                        ui.horizontal(|ui| {
                            if ui
                                .add_enabled(
                                    !self.updating,
                                    egui::Button::new("Check launcher update"),
                                )
                                .clicked()
                            {
                                self.check_launcher_updates(false);
                            }
                            if ui
                                .add_enabled(!self.updating, egui::Button::new("Update launcher"))
                                .clicked()
                            {
                                self.check_launcher_updates(true);
                            }
                        });
                    },
                );

                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    if ui.button("Save settings").clicked() {
                        self.save();
                    }
                    ui.small(format!("Config: {}", Settings::path().display()));
                });
            });
        });
    }
}

fn headless(args: &[String]) -> i32 {
    let mut settings = Settings::load();
    let check = args.iter().any(|a| a == "--check");
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--manifest" if i + 1 < args.len() => {
                settings.manifest = args[i + 1].clone();
                i += 2;
            }
            "--target" if i + 1 < args.len() => {
                settings.survivors_bin = args[i + 1].clone();
                i += 2;
            }
            _ => i += 1,
        }
    }
    let target = settings.survivors_path();
    if target.as_os_str().is_empty() {
        eprintln!("no target; pass --target PATH or set survivors_bin in the config");
        return 1;
    }
    if check {
        match update::fetch(&settings.manifest) {
            Ok(m) => {
                let local = update::sha256_file(&target).ok();
                if local.as_deref() == Some(m.sha256.as_str()) {
                    println!("Up to date: {} ({})", m.version, m.built);
                } else {
                    println!(
                        "Update available: {} ({} bytes, {}){}",
                        m.version,
                        m.size,
                        m.built,
                        if m.notes.trim().is_empty() {
                            String::new()
                        } else {
                            format!(" — {}", m.notes.trim())
                        }
                    );
                }
                0
            }
            Err(e) => {
                eprintln!("{e:#}");
                1
            }
        }
    } else {
        let mut progress = |line: String| eprintln!("{line}");
        match update::update(&settings.manifest, &target, &mut progress) {
            Ok(Some(m)) => {
                println!("Installed {} -> {}", m.version, target.display());
                0
            }
            Ok(None) => {
                println!("Already up to date.");
                0
            }
            Err(e) => {
                eprintln!("{e:#}");
                1
            }
        }
    }
}

fn self_update_cli(args: &[String]) -> i32 {
    let mut settings = Settings::load();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--manifest" if i + 1 < args.len() => {
                settings.launcher_manifest = args[i + 1].clone();
                i += 2;
            }
            _ => i += 1,
        }
    }
    let manifest = settings.launcher_manifest.trim().to_string();
    if manifest.is_empty() {
        eprintln!("no launcher manifest; pass --manifest URL or set launcher_manifest in the config");
        return 1;
    }
    if args.iter().any(|a| a == "--self-check") {
        let m = match update::fetch(&manifest) {
            Ok(m) => m,
            Err(e) => {
                eprintln!("{e:#}");
                return 1;
            }
        };
        let local = std::env::current_exe()
            .ok()
            .and_then(|exe| update::sha256_file(&exe).ok());
        match local {
            Some(l) if l == m.sha256 => println!("Up to date: {} ({})", m.version, m.built),
            Some(_) => println!("Launcher update available: {} ({})", m.version, m.built),
            None => {
                eprintln!("cannot read the running launcher binary");
                return 1;
            }
        }
        return 0;
    }
    let mut progress = |line: String| eprintln!("{line}");
    match update::update_self(&manifest, &mut progress) {
        Ok(Some(m)) => {
            println!("Installed launcher {}; restart to apply", m.version);
            0
        }
        Ok(None) => {
            println!("Already up to date.");
            0
        }
        Err(e) => {
            eprintln!("{e:#}");
            1
        }
    }
}

fn profile_cli(args: &[String]) -> i32 {
    let mut settings = Settings::load();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--api" if i + 1 < args.len() => {
                settings.api_base = args[i + 1].clone();
                i += 2;
            }
            "--state" if i + 1 < args.len() => {
                settings.survivors_state = args[i + 1].clone();
                i += 2;
            }
            _ => i += 1,
        }
    }
    let result = if args.iter().any(|a| a == "--profile-create") {
        profile::create(&settings.api_base).map(|p| format!("profile {}", p.id))
    } else if args.iter().any(|a| a == "--profile-forget") {
        profile::Profile::forget().map(|_| "profile forgotten".to_string())
    } else {
        let Some(p) = profile::Profile::load() else {
            eprintln!("no profile linked; run --profile-create first");
            return 1;
        };
        if args.iter().any(|a| a == "--profile-push") {
            profile::push(&settings.api_base, &p, &settings).map(|v| format!("cloud save v{v}"))
        } else if args.iter().any(|a| a == "--profile-pull") {
            profile::pull(&settings.api_base, &p, &settings).map(|found| {
                if found {
                    "cloud save pulled".into()
                } else {
                    "no cloud save".into()
                }
            })
        } else {
            profile::cloud_status(&settings.api_base, &p)
        }
    };
    match result {
        Ok(msg) => {
            println!("{msg}");
            0
        }
        Err(e) => {
            eprintln!("{e:#}");
            1
        }
    }
}

fn shop_cli(args: &[String]) -> i32 {
    let mut settings = Settings::load();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--api" if i + 1 < args.len() => {
                settings.api_base = args[i + 1].clone();
                i += 2;
            }
            _ => i += 1,
        }
    }
    let Some(profile) = profile::Profile::load() else {
        eprintln!("no profile linked; run --profile-create first");
        return 1;
    };
    let buy_sku = args
        .iter()
        .position(|a| a == "--buy")
        .and_then(|i| args.get(i + 1));
    let result = if let Some(sku) = buy_sku {
        shop::buy(&settings.api_base, &profile, sku).map(|ack| {
            format!(
                "bought {} for {} Mortal · {} left\n",
                ack.name, ack.price, ack.balance
            )
        })
    } else {
        shop::load(&settings.api_base, &profile).map(|view| {
            let mut out = format!("balance: {} Mortal\n", view.balance);
            for item in &view.items {
                out.push_str(&format!(
                    "{:<20} {:>4} Mortal  {}{}\n",
                    item.name,
                    item.price,
                    item.description,
                    if view.owned.contains(&item.sku) {
                        " [owned]"
                    } else {
                        ""
                    }
                ));
            }
            out
        })
    };
    match result {
        Ok(msg) => {
            print!("{msg}");
            0
        }
        Err(e) => {
            eprintln!("{e:#}");
            1
        }
    }
}

fn mmo_patch_cli(args: &[String]) -> i32 {
    let mut settings = Settings::load();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--client" if i + 1 < args.len() => {
                settings.mmo_client = args[i + 1].clone();
                i += 2;
            }
            "--manifest" if i + 1 < args.len() => {
                settings.mmo_manifest = args[i + 1].clone();
                i += 2;
            }
            _ => i += 1,
        }
    }
    let Some(client) = settings.mmo_path() else {
        eprintln!("no client folder; pass --client PATH or set mmo_client in the config");
        return 1;
    };
    if args.iter().any(|a| a == "--mmo-patch-install") {
        let m = match client_patch::fetch(&settings.mmo_manifest) {
            Ok(m) => m,
            Err(e) => {
                eprintln!("{e:#}");
                return 1;
            }
        };
        let run = (|| -> Result<(), anyhow::Error> {
            let bytes =
                client_patch::download(&m.addon_pack_url, m.addon_pack_size, &m.addon_pack_sha256)?;
            let n = client_patch::install_addon_pack(&client, &bytes, &m.version)?;
            if let (Some(url), Some(sha)) = (&m.patch_url, &m.patch_sha256) {
                let bytes = client_patch::download(url, m.patch_size.unwrap_or(0), sha)?;
                client_patch::install_patch_mpq(&client, &bytes)?;
            }
            let realmlist = settings.realmlist.trim();
            let realmlist = if realmlist.is_empty() {
                m.realmlist.as_str()
            } else {
                realmlist
            };
            launch::set_realmlist(&client, realmlist).ok();
            println!(
                "installed {n} files (MortalUI {}), realmlist {realmlist}",
                m.version
            );
            Ok(())
        })();
        match run {
            Ok(()) => 0,
            Err(e) => {
                eprintln!("{e:#}");
                1
            }
        }
    } else {
        match client_patch::fetch(&settings.mmo_manifest) {
            Ok(m) => {
                println!("{}", client_patch::status(&client, &m));
                0
            }
            Err(e) => {
                eprintln!("{e:#}");
                1
            }
        }
    }
}

fn main() -> eframe::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args
        .iter()
        .any(|a| a == "--mmo-patch-check" || a == "--mmo-patch-install")
    {
        std::process::exit(mmo_patch_cli(&args));
    }
    if args.iter().any(|a| a.starts_with("--profile")) {
        std::process::exit(profile_cli(&args));
    }
    if args.iter().any(|a| a == "--shop" || a == "--buy") {
        std::process::exit(shop_cli(&args));
    }
    if args.iter().any(|a| a == "--self-check" || a == "--self-update") {
        std::process::exit(self_update_cli(&args));
    }
    if args.iter().any(|a| a == "--check" || a == "--update") {
        std::process::exit(headless(&args));
    }
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([940.0, 720.0])
            .with_min_inner_size([760.0, 560.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Mortal Warcraft Launcher",
        options,
        Box::new(|cc| Ok(Box::new(App::new(cc)))),
    )
}
