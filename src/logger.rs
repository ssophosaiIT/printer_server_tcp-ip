use chrono::Local;
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::PathBuf;

pub fn get_today_log_path() -> PathBuf {
    let date_str = Local::now().format("%Y-%m-%d").to_string();
    PathBuf::from("logs").join(format!("print_{}.log", date_str))
}

pub fn write_log(client_ip: &str, printer_name: &str, bytes_len: usize, status: &str) -> io::Result<()> {
    let path = get_today_log_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }

    let timestamp = Local::now().format("%Y-%m-%d %H:%M:%S");
    let log_line = format!(
        "[{}] IP: {} | Printer: {} | Size: {} bytes | Status: {}\n",
        timestamp, client_ip, printer_name, bytes_len, status
    );

    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)?;

    file.write_all(log_line.as_bytes())?;
    print!("{}", log_line);
    Ok(())
}

pub fn show_today_logs() {
    let path = get_today_log_path();
    println!("\n=== ประวัติการพิมพ์ประจำวันล่าสุด ({}) ===", Local::now().format("%Y-%m-%d"));
    match fs::read_to_string(&path) {
        Ok(content) if !content.trim().is_empty() => println!("{}", content),
        _ => println!("(ยังไม่มีรายการพิมพ์ในวันนี้)\n"),
    }
    println!("================================================\n");
}