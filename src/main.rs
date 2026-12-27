#![windows_subsystem = "windows"]

mod logger;
mod notifier;
mod spooler;

use eframe::egui;
use serde::{Deserialize, Serialize};
use std::fs::{self, File};
use std::io::{self, BufRead, BufReader, Write};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use tokio::io::AsyncReadExt;
use tokio::net::TcpListener;
use tokio::sync::oneshot;
use tray_icon::menu::{Menu, MenuEvent, MenuItem};
use tray_icon::{Icon, TrayIconBuilder};
use windows_sys::Win32::System::Console::{
    AllocConsole, FreeConsole, GetStdHandle, SetConsoleCP, SetConsoleOutputCP, WriteConsoleInputW,
    INPUT_RECORD, KEY_EVENT, KEY_EVENT_RECORD, STD_INPUT_HANDLE,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    DispatchMessageW, PeekMessageW, TranslateMessage, MSG, PM_REMOVE,
};
use winrt_notification::{Duration, Sound, Toast};

const CONFIG_FILE: &str = "config.json";
const DEFAULT_PORT: u16 = 1340;

#[derive(Debug, Clone, Serialize, Deserialize)]
struct AppConfig {
    printer_name: String,
    port: u16,
}

/// คืนค่า Path เต็มของ config.json ในโฟลเดอร์เดียวกับไฟล์ .exe
fn get_config_path() -> PathBuf {
    if let Ok(mut exe_path) = std::env::current_exe() {
        exe_path.pop(); // ตัดชื่อไฟล์ .exe ออก เหลือแค่โฟลเดอร์
        exe_path.push(CONFIG_FILE);
        return exe_path;
    }
    PathBuf::from(CONFIG_FILE)
}

fn load_config() -> Option<AppConfig> {
    let path = get_config_path();
    if !path.exists() {
        return None;
    }
    let content = fs::read_to_string(&path).ok()?;
    let cfg: AppConfig = serde_json::from_str(&content).ok()?;
    if cfg.printer_name.trim().is_empty() || cfg.port == 0 {
        return None;
    }
    Some(cfg)
}

fn save_config(cfg: &AppConfig) -> io::Result<()> {
    let path = get_config_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let json = serde_json::to_string_pretty(cfg)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
    fs::write(path, json)
}

fn notify_status(title: &str, message: &str) {
    let _ = Toast::new(Toast::POWERSHELL_APP_ID)
        .title(title)
        .text1(message)
        .sound(Some(Sound::Default))
        .duration(Duration::Short)
        .show();
}

/// ฝังไฟล์ assets/app.ico เข้าไปใน .exe และแปลงเป็น Icon ของ tray-icon
fn load_tray_icon() -> Icon {
    let icon_bytes = include_bytes!("../assets/app.ico");
    let image = image::load_from_memory(icon_bytes)
        .expect("Failed to decode assets/app.ico")
        .into_rgba8();
    let (width, height) = image.dimensions();
    let rgba = image.into_raw();
    Icon::from_rgba(rgba, width, height).expect("Failed to create tray icon")
}

// ==========================================
// ส่วนของ GUI Setup (Tailwind CSS Style)
// ==========================================
struct SetupGuiApp {
    printer_name: String,
    port: String,
    error_msg: String,
    result: Arc<Mutex<Option<AppConfig>>>,
}

impl eframe::App for SetupGuiApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let slate_50 = egui::Color32::from_rgb(248, 250, 252);
        let slate_200 = egui::Color32::from_rgb(226, 232, 240);
        let slate_300 = egui::Color32::from_rgb(203, 213, 225);
        let slate_500 = egui::Color32::from_rgb(100, 116, 139);
        let slate_700 = egui::Color32::from_rgb(51, 65, 85);
        let slate_900 = egui::Color32::from_rgb(15, 23, 42);
        let indigo_50 = egui::Color32::from_rgb(238, 242, 255);
        let indigo_600 = egui::Color32::from_rgb(79, 70, 229);
        let rose_50 = egui::Color32::from_rgb(255, 241, 242);
        let rose_200 = egui::Color32::from_rgb(254, 205, 211);
        let rose_700 = egui::Color32::from_rgb(190, 18, 60);

        let panel_frame = egui::Frame::none()
            .fill(slate_50)
            .inner_margin(egui::Margin::same(18.0_f32));

        egui::CentralPanel::default()
            .frame(panel_frame)
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    // Header
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.label(
                                egui::RichText::new("Rust Printer Server")
                                    .size(19.0_f32)
                                    .strong()
                                    .color(slate_900),
                            );
                            ui.label(
                                egui::RichText::new("ตั้งค่าเครื่องพิมพ์และพอร์ตสำหรับรับงานพิมพ์ (Raw TCP)")
                                    .size(12.5_f32)
                                    .color(slate_500),
                            );
                        });

                        ui.with_layout(egui::Layout::right_to_left(egui::Align::TOP), |ui| {
                            egui::Frame::none()
                                .fill(indigo_50)
                                .rounding(egui::Rounding::same(99.0_f32))
                                .inner_margin(egui::Margin::symmetric(10.0_f32, 4.0_f32))
                                .show(ui, |ui| {
                                    ui.label(
                                        egui::RichText::new("v1.4.0")
                                            .size(11.0_f32)
                                            .strong()
                                            .color(indigo_600),
                                    );
                                });
                        });
                    });

                    ui.add_space(14.0_f32);

                    // Main Card (bg-white rounded-xl border border-slate-200)
                    egui::Frame::none()
                        .fill(egui::Color32::WHITE)
                        .stroke(egui::Stroke::new(1.0_f32, slate_200))
                        .rounding(egui::Rounding::same(12.0_f32))
                        .inner_margin(egui::Margin::same(16.0_f32))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());

                            // Printer Name Field
                            ui.label(
                                egui::RichText::new("ชื่อเครื่องพิมพ์ (Printer Name)")
                                    .size(13.0_f32)
                                    .strong()
                                    .color(slate_700),
                            );
                            ui.add_space(2.0_f32);
                            ui.add(
                                egui::TextEdit::singleline(&mut self.printer_name)
                                    .desired_width(f32::INFINITY)
                                    .margin(egui::vec2(10.0_f32, 8.0_f32))
                                    .hint_text("เช่น HP LaserJet Pro M404dn"),
                            );

                            ui.add_space(12.0_f32);

                            // Port Field
                            ui.label(
                                egui::RichText::new("หมายเลข Port (ค่าเริ่มต้น 1340)")
                                    .size(13.0_f32)
                                    .strong()
                                    .color(slate_700),
                            );
                            ui.add_space(2.0_f32);
                            ui.add(
                                egui::TextEdit::singleline(&mut self.port)
                                    .desired_width(140.0_f32)
                                    .margin(egui::vec2(10.0_f32, 8.0_f32))
                                    .hint_text("1340"),
                            );

                            // Error Alert Box
                            if !self.error_msg.is_empty() {
                                ui.add_space(12.0_f32);
                                egui::Frame::none()
                                    .fill(rose_50)
                                    .stroke(egui::Stroke::new(1.0_f32, rose_200))
                                    .rounding(egui::Rounding::same(8.0_f32))
                                    .inner_margin(egui::Margin::symmetric(12.0_f32, 8.0_f32))
                                    .show(ui, |ui| {
                                        ui.set_width(ui.available_width());
                                        ui.label(
                                            egui::RichText::new(&self.error_msg)
                                                .size(12.5_f32)
                                                .color(rose_700),
                                        );
                                    });
                            }
                        });

                    ui.add_space(16.0_f32);

                    // Action Buttons (จัดชิดขวา)
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let save_btn = egui::Button::new(
                            egui::RichText::new("บันทึกและเริ่มทำงาน")
                                .size(13.0_f32)
                                .strong()
                                .color(egui::Color32::WHITE),
                        )
                        .fill(indigo_600)
                        .rounding(egui::Rounding::same(8.0_f32))
                        .min_size(egui::vec2(148.0_f32, 36.0_f32));

                        if ui.add(save_btn).clicked() {
                            let printer = self.printer_name.trim().to_string();
                            let port_text = self.port.trim();
                            let port_res = if port_text.is_empty() {
                                Ok(DEFAULT_PORT)
                            } else {
                                port_text.parse::<u16>()
                            };

                            if printer.is_empty() {
                                self.error_msg = "กรุณาระบุชื่อเครื่องพิมพ์".to_string();
                            } else if !matches!(port_res, Ok(p) if p > 0) {
                                self.error_msg =
                                    "หมายเลข Port ไม่ถูกต้อง (ต้องอยู่ระหว่าง 1–65535)".to_string();
                            } else {
                                let cfg = AppConfig {
                                    printer_name: printer,
                                    port: port_res.unwrap(),
                                };
                                if let Err(e) = save_config(&cfg) {
                                    self.error_msg = format!("บันทึกไฟล์ไม่สำเร็จ: {}", e);
                                } else {
                                    *self.result.lock().unwrap() = Some(cfg);
                                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                                }
                            }
                        }

                        let cancel_btn = egui::Button::new(
                            egui::RichText::new("ยกเลิก")
                                .size(13.0_f32)
                                .color(slate_700),
                        )
                        .fill(egui::Color32::WHITE)
                        .stroke(egui::Stroke::new(1.0_f32, slate_300))
                        .rounding(egui::Rounding::same(8.0_f32))
                        .min_size(egui::vec2(88.0_f32, 36.0_f32));

                        if ui.add(cancel_btn).clicked() {
                            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                        }
                    });
                });
            });
    }
}

fn setup_thai_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    let font_paths = [
        "C:\\Windows\\Fonts\\leelawui.ttf",
        "C:\\Windows\\Fonts\\tahoma.ttf",
    ];

    for path in font_paths {
        if let Ok(font_data) = std::fs::read(path) {
            fonts.font_data.insert(
                "thai_font".to_owned(),
                egui::FontData::from_owned(font_data),
            );
            fonts
                .families
                .entry(egui::FontFamily::Proportional)
                .or_default()
                .insert(0, "thai_font".to_owned());
            fonts
                .families
                .entry(egui::FontFamily::Monospace)
                .or_default()
                .insert(0, "thai_font".to_owned());
            ctx.set_fonts(fonts);
            break;
        }
    }
}

fn setup_tailwind_theme(ctx: &egui::Context) {
    let mut style = (*ctx.style()).clone();
    let mut visuals = egui::Visuals::light();

    visuals.window_fill = egui::Color32::from_rgb(248, 250, 252);
    visuals.panel_fill = egui::Color32::from_rgb(248, 250, 252);
    visuals.faint_bg_color = egui::Color32::from_rgb(241, 245, 249);
    visuals.extreme_bg_color = egui::Color32::WHITE;

    visuals.window_stroke =
        egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(226, 232, 240));
    visuals.widgets.noninteractive.bg_stroke =
        egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(226, 232, 240));
    visuals.widgets.inactive.bg_stroke =
        egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(203, 213, 225));
    visuals.widgets.hovered.bg_stroke =
        egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(148, 163, 184));
    visuals.widgets.active.bg_stroke =
        egui::Stroke::new(1.5_f32, egui::Color32::from_rgb(79, 70, 229));

    visuals.widgets.inactive.weak_bg_fill = egui::Color32::from_rgb(241, 245, 249);
    visuals.widgets.hovered.weak_bg_fill = egui::Color32::from_rgb(226, 232, 240);
    visuals.widgets.active.weak_bg_fill = egui::Color32::from_rgb(203, 213, 225);

    visuals.override_text_color = Some(egui::Color32::from_rgb(30, 41, 59));

    visuals.selection.bg_fill = egui::Color32::from_rgb(224, 231, 255);
    visuals.selection.stroke =
        egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(79, 70, 229));

    let rounding = egui::Rounding::same(8.0_f32);
    visuals.window_rounding = egui::Rounding::same(12.0_f32);
    visuals.widgets.noninteractive.rounding = rounding;
    visuals.widgets.inactive.rounding = rounding;
    visuals.widgets.hovered.rounding = rounding;
    visuals.widgets.active.rounding = rounding;

    style.spacing.item_spacing = egui::vec2(10.0_f32, 10.0_f32);
    style.spacing.button_padding = egui::vec2(16.0_f32, 8.0_f32);
    style.spacing.text_edit_width = 280.0_f32;

    style.visuals = visuals;
    ctx.set_style(style);
}

fn try_run_gui_setup(current: Option<&AppConfig>) -> Result<Option<AppConfig>, String> {
    let (default_printer, default_port) = match current {
        // มีค่าเดิมแล้ว -> แสดงค่าเดิมให้แก้ไขได้
        Some(cfg) => (cfg.printer_name.clone(), cfg.port.to_string()),
        // ยังไม่เคยตั้งค่า -> ให้เป็นค่าว่าง เพื่อแสดง Placeholder ใน Textbox
        None => (String::new(), String::new()),
    };

    let result_arc = Arc::new(Mutex::new(None));
    let result_clone = Arc::clone(&result_arc);

    let panic_res = catch_unwind(AssertUnwindSafe(|| {
        let options = eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default()
                .with_inner_size([480.0_f32, 390.0_f32])
                .with_min_inner_size([420.0_f32, 360.0_f32])
                .with_resizable(true),
            renderer: eframe::Renderer::Glow,
            ..Default::default()
        };

        eframe::run_native(
            "Rust Printer Server - ตั้งค่า",
            options,
            Box::new(move |cc| {
                setup_thai_fonts(&cc.egui_ctx);
                setup_tailwind_theme(&cc.egui_ctx);
                Box::new(SetupGuiApp {
                    printer_name: default_printer,
                    port: default_port,
                    error_msg: String::new(),
                    result: result_clone,
                })
            }),
        )
    }));

    match panic_res {
        Ok(Ok(())) => {
            let cfg = result_arc.lock().unwrap().take();
            Ok(cfg)
        }
        Ok(Err(e)) => Err(format!("GUI Error: {:?}", e)),
        Err(_) => Err("GUI crashed / panicked while initializing".to_string()),
    }
}

// ==========================================
// ส่วนของ CLI Fallback (รองรับ UTF-8 และแก้ไขค่าเดิมได้)
// ==========================================
fn prefill_console_input(text: &str) {
    if text.is_empty() {
        return;
    }
    let mut records: Vec<INPUT_RECORD> = Vec::new();
    for unit in text.encode_utf16() {
        let mut key_down: KEY_EVENT_RECORD = unsafe { std::mem::zeroed() };
        key_down.bKeyDown = 1;
        key_down.wRepeatCount = 1;
        key_down.uChar.UnicodeChar = unit;

        let mut rec_down: INPUT_RECORD = unsafe { std::mem::zeroed() };
        rec_down.EventType = KEY_EVENT as u16;
        rec_down.Event.KeyEvent = key_down;
        records.push(rec_down);

        let mut key_up = key_down;
        key_up.bKeyDown = 0;

        let mut rec_up: INPUT_RECORD = unsafe { std::mem::zeroed() };
        rec_up.EventType = KEY_EVENT as u16;
        rec_up.Event.KeyEvent = key_up;
        records.push(rec_up);
    }

    unsafe {
        let handle = GetStdHandle(STD_INPUT_HANDLE);
        if handle != 0 && handle != -1 {
            let mut written: u32 = 0;
            WriteConsoleInputW(handle, records.as_ptr(), records.len() as u32, &mut written);
        }
    }
}

fn run_cli_setup(current: Option<&AppConfig>, fallback_reason: Option<&str>) -> Option<AppConfig> {
    unsafe {
        AllocConsole();
        SetConsoleOutputCP(65001);
        SetConsoleCP(65001);
    }

    let mut out = File::create("CONOUT$").ok()?;
    let mut reader = BufReader::new(File::open("CONIN$").ok()?);

    let (default_printer, default_port) = match current {
        Some(cfg) => (cfg.printer_name.clone(), cfg.port),
        None => (String::new(), DEFAULT_PORT),
    };

    let _ = writeln!(out, "==========================================");
    let _ = writeln!(out, "   Rust Printer Server - ตั้งค่าเครื่องพิมพ์");
    let _ = writeln!(out, "==========================================");
    if let Some(reason) = fallback_reason {
        let _ = writeln!(out, "\n[แจ้งเตือน] เปิดโหมด CLI");
        let _ = writeln!(out, "สาเหตุ: {}\n", reason);
    } else {
        let _ = writeln!(out);
    }
    let _ = writeln!(out, "(สามารถกด Backspace เพื่อแก้ไขค่าเดิม หรือกด Enter เพื่อใช้ค่าที่แสดง)\n");

    let printer_name = loop {
        let _ = write!(out, "ชื่อเครื่องพิมพ์ (Printer Name): ");
        let _ = out.flush();
        prefill_console_input(&default_printer);

        let mut input = String::new();
        if reader.read_line(&mut input).is_ok() {
            let trimmed = input.trim();
            if !trimmed.is_empty() {
                break trimmed.to_string();
            }
        }
    };

    let _ = write!(out, "หมายเลข Port: ");
    let _ = out.flush();
    prefill_console_input(&default_port.to_string());

    let mut port_input = String::new();
    let _ = reader.read_line(&mut port_input);
    let port: u16 = port_input.trim().parse().unwrap_or(default_port);

    let new_cfg = AppConfig { printer_name, port };

    if let Err(e) = save_config(&new_cfg) {
        let _ = writeln!(out, "\n❌ บันทึกไฟล์ {} ไม่สำเร็จ: {}", CONFIG_FILE, e);
        let _ = write!(out, "กด Enter เพื่อปิดหน้าต่าง...");
        let _ = out.flush();
        let mut dummy = String::new();
        let _ = reader.read_line(&mut dummy);
        unsafe {
            FreeConsole();
        }
        return None;
    }

    let _ = writeln!(out, "\n✅ บันทึกการตั้งค่าลง {} เรียบร้อยแล้ว!", CONFIG_FILE);
    let _ = writeln!(out, "   เครื่องพิมพ์ : {}", new_cfg.printer_name);
    let _ = writeln!(out, "   Port         : {}", new_cfg.port);
    let _ = writeln!(out, "\nโปรแกรมจะซ่อนหน้าต่างและทำงานเบื้องหลัง...");
    let _ = out.flush();

    std::thread::sleep(std::time::Duration::from_secs(2));
    unsafe {
        FreeConsole();
    }

    Some(new_cfg)
}

fn run_setup_with_fallback(current: Option<&AppConfig>, force_cli: bool) -> Option<AppConfig> {
    if force_cli {
        return run_cli_setup(current, Some("เปิดด้วยคำสั่ง --cli (บังคับโหมด CLI)"));
    }

    match try_run_gui_setup(current) {
        Ok(cfg) => cfg,
        Err(reason) => {
            let _ = logger::write_log(
                "SYSTEM",
                "SETUP",
                0,
                &format!("GUI fallback to CLI: {}", reason),
            );
            run_cli_setup(current, Some(&reason))
        }
    }
}

// ==========================================
// ส่วนของ TCP Print Server
// ==========================================
fn start_server(
    runtime: &Arc<tokio::runtime::Runtime>,
    cfg: AppConfig,
) -> oneshot::Sender<()> {
    let (tx, mut rx) = oneshot::channel::<()>();
    let listen_addr = format!("0.0.0.0:{}", cfg.port);

    runtime.spawn(async move {
        let listener = match TcpListener::bind(&listen_addr).await {
            Ok(l) => l,
            Err(e) => {
                let err_msg = format!("เปิด Port {} ไม่สำเร็จ: {}", cfg.port, e);
                let _ = logger::write_log("SYSTEM", &cfg.printer_name, 0, &err_msg);
                notify_status("❌ Rust Printer Server ผิดพลาด", &err_msg);
                return;
            }
        };

        let _ = logger::write_log(
            "SYSTEM",
            &cfg.printer_name,
            0,
            &format!("STARTED on Port {}", cfg.port),
        );
        notify_status(
            "✅ Rust Printer Server ทำงานเบื้องหลัง",
            &format!("Port: {} | เครื่องพิมพ์: {}", cfg.port, cfg.printer_name),
        );

        loop {
            tokio::select! {
                _ = &mut rx => {
                    let _ = logger::write_log("SYSTEM", &cfg.printer_name, 0, "STOPPED / RESTARTING");
                    break;
                }
                accept_res = listener.accept() => {
                    if let Ok((mut socket, addr)) = accept_res {
                        let client_ip = addr.ip().to_string();
                        let printer = cfg.printer_name.clone();

                        tokio::spawn(async move {
                            let mut buffer = Vec::new();
                            match socket.read_to_end(&mut buffer).await {
                                Ok(n) if n > 0 => {
                                    let p_clone = printer.clone();
                                    let result = tokio::task::spawn_blocking(move || {
                                        spooler::send_raw_to_printer(&p_clone, &buffer)
                                    })
                                    .await;

                                    let status = match result {
                                        Ok(Ok(_)) => "SUCCESS".to_string(),
                                        Ok(Err(e)) => format!("SPOOLER_ERROR: {}", e),
                                        Err(e) => format!("TASK_ERROR: {}", e),
                                    };

                                    let _ = logger::write_log(&client_ip, &printer, n, &status);
                                    notifier::notify_print_job(&client_ip, &printer, n, &status);
                                }
                                Ok(_) => {}
                                Err(e) => {
                                    let _ = logger::write_log(
                                        &client_ip,
                                        &printer,
                                        0,
                                        &format!("TCP_ERROR: {}", e),
                                    );
                                }
                            }
                        });
                    }
                }
            }
        }
    });

    tx
}

// ==========================================
// Main Entry Point
// ==========================================
fn main() {
    let force_cli = std::env::args().any(|arg| arg == "--cli");

    let mut current_cfg = if force_cli {
        let existing = load_config();
        match run_setup_with_fallback(existing.as_ref(), true) {
            Some(cfg) => cfg,
            None => return,
        }
    } else {
        match load_config() {
            Some(cfg) => cfg,
            None => match run_setup_with_fallback(None, false) {
                Some(cfg) => cfg,
                None => return,
            },
        }
    };

    let runtime = Arc::new(
        tokio::runtime::Runtime::new().expect("Failed to create Tokio runtime"),
    );

    let mut shutdown_tx = Some(start_server(&runtime, current_cfg.clone()));

    let tray_menu = Menu::new();
    let item_setup = MenuItem::new("ตั้งค่าปริ้นเตอร์", true, None);
    let item_exit = MenuItem::new("ออกจากโปรแกรม", true, None);

    tray_menu
        .append(&item_setup)
        .expect("Failed to append setup menu item");
    tray_menu
        .append(&item_exit)
        .expect("Failed to append exit menu item");

    let icon = load_tray_icon();
    let tooltip = format!("Rust Printer Server (Port {})", current_cfg.port);

    let tray_icon = TrayIconBuilder::new()
        .with_menu(Box::new(tray_menu))
        .with_tooltip(&tooltip)
        .with_icon(icon)
        .build()
        .expect("Failed to build tray icon");

    let menu_channel = MenuEvent::receiver();

    unsafe {
        let mut msg: MSG = std::mem::zeroed();
        loop {
            while PeekMessageW(&mut msg, 0, 0, 0, PM_REMOVE) != 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }

            if let Ok(event) = menu_channel.try_recv() {
                if event.id == item_setup.id() {
                    if let Some(new_cfg) = run_setup_with_fallback(Some(&current_cfg), force_cli) {
                        if let Some(tx) = shutdown_tx.take() {
                            let _ = tx.send(());
                        }
                        std::thread::sleep(std::time::Duration::from_millis(150));

                        current_cfg = new_cfg;
                        let _ = tray_icon.set_tooltip(Some(format!(
                            "Rust Printer Server (Port {})",
                            current_cfg.port
                        )));
                        shutdown_tx = Some(start_server(&runtime, current_cfg.clone()));
                    }
                } else if event.id == item_exit.id() {
                    if let Some(tx) = shutdown_tx.take() {
                        let _ = tx.send(());
                    }
                    break;
                }
            }

            std::thread::sleep(std::time::Duration::from_millis(50));
        }
    }
}