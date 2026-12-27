use winrt_notification::{Duration, Sound, Toast};

pub fn notify_print_job(client_ip: &str, printer_name: &str, bytes_len: usize, status: &str) {
    let size_kb = bytes_len as f64 / 1024.0;
    let body_text = format!(
        "จากเครื่อง: {}\nเครื่องพิมพ์: {}\nขนาด: {:.2} KB | สถานะ: {}",
        client_ip, printer_name, size_kb, status
    );

    let _ = Toast::new(Toast::POWERSHELL_APP_ID)
        .title("🖨️ รายการสั่งพิมพ์ใหม่")
        .text1(&body_text)
        .sound(Some(Sound::Default))
        .duration(Duration::Short)
        .show();
}