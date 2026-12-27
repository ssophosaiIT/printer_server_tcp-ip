[Setup]
AppName=Rust Printer Server
AppVersion=1.4.0
DefaultDirName=C:\auto_printserver
DefaultGroupName=Rust Printer Server
OutputDir=application
OutputBaseFilename=RustPrinterServer_Setup_v1.4.0
Compression=lzma
SolidCompression=yes
SetupIconFile=assets\app.ico
PrivilegesRequired=admin

[Files]
; นำไฟล์ exe ที่ Build เสร็จแล้วไปวางในโฟลเดอร์ติดตั้ง
Source: "target\release\rust_print_server.exe"; DestDir: "{app}"; DestName: "rust_print_server.exe"; Flags: ignoreversion

[Icons]
; Shortcut ในโฟลเดอร์ติดตั้งและ Start Menu (ทั้ง GUI และ CLI)
Name: "{app}\Rust Printer Server (GUI)"; Filename: "{app}\rust_print_server.exe"; WorkingDir: "{app}"
Name: "{app}\Rust Printer Server (CLI)"; Filename: "{app}\rust_print_server.exe"; Parameters: "--cli"; WorkingDir: "{app}"

Name: "{group}\Rust Printer Server (GUI)"; Filename: "{app}\rust_print_server.exe"; WorkingDir: "{app}"
Name: "{group}\Rust Printer Server (CLI)"; Filename: "{app}\rust_print_server.exe"; Parameters: "--cli"; WorkingDir: "{app}"

; ให้เปิดอัตโนมัติตอนเปิดเครื่อง Windows (Startup)
Name: "{commonstartup}\Rust Printer Server"; Filename: "{app}\rust_print_server.exe"; WorkingDir: "{app}"

[Run]
; ตัวเลือกให้เปิดโปรแกรมทันทีหลังติดตั้งเสร็จ
Filename: "{app}\rust_print_server.exe"; Description: "เปิดใช้งาน Rust Printer Server ทันที"; Flags: nowait postinstall skipifsilent