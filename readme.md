<div align="center">

  <h1>🖨️ Rust Printer Server (v1.4.0)</h1>
  <p>
    <strong>ระบบเซิร์ฟเวอร์รับงานพิมพ์ผ่านเครือข่าย (Raw TCP/IP Port 1340)</strong><br />
    พัฒนาด้วยภาษา Rust สำหรับโรงพยาบาลพิบูลมังสาหาร (PBH) และหน่วยงานในสังกัด
  </p>

  <p>
    <img src="https://img.shields.io/badge/Version-v1.4.0-blue?style=for-the-badge" alt="Version" />
    <img src="https://img.shields.io/badge/Platform-Windows%2010%20%7C%2011-0078D6?style=for-the-badge&logo=windows" alt="Platform" />
    <img src="https://img.shields.io/badge/Built%20with-Rust-orange?style=for-the-badge&logo=rust" alt="Rust" />
    <img src="https://img.shields.io/badge/Installer-WiX%20MSI-success?style=for-the-badge" alt="MSI Installer" />
  </p>

  <p>
    <a href="https://github.com/ssophosaiIT/printer_server_tcp-ip/releases/latest">
      <strong>⬇️ ดาวน์โหลดเวอร์ชันล่าสุด (.msi)</strong>
    </a>
    •
    <a href="#-ขั้นตอนการติดตั้งสำหรับผู้ใช้งานทั่วไป">คู่มือการติดตั้ง</a>
    •
    <a href="#-การตรวจสอบความปลอดภัย-sha-256">ตรวจสอบความปลอดภัย</a>
    •
    <a href="#-การถอนการติดตั้ง">การถอนการติดตั้ง</a>
  </p>

</div>

<hr />

<h2>📖 เกี่ยวกับโปรเจกต์</h2>
<p>
  <strong>Rust Printer Server</strong> เป็นโปรแกรมสำหรับทำหน้าที่เป็น Print Server ขนาดเล็กบนระบบปฏิบัติการ Windows เพื่อรับข้อมูลการพิมพ์แบบ Raw TCP/IP ผ่านพอร์ต <code>1340</code> โดยไม่จำเป็นต้องพึ่งพาบริการ LPR/LPD ของ Windows ซึ่งช่วยให้การพิมพ์งานจากระบบสารสนเทศโรงพยาบาลมีความเสถียร รวดเร็ว และรองรับภาษาไทย (UTF-8)
</p>

<h3>✨ คุณสมบัติเด่น</h3>
<table>
  <thead>
    <tr>
      <th align="left">หัวข้อ</th>
      <th align="left">รายละเอียด</th>
    </tr>
  </thead>
  <tbody>
    <tr>
      <td><strong>⚡ ประสิทธิภาพสูง</strong></td>
      <td>พัฒนาด้วยภาษา Rust เป็น Native Binary ทำงานได้รวดเร็ว กินทรัพยากรเครื่องน้อยมาก</td>
    </tr>
    <tr>
      <td><strong>🛡️ ติดตั้งปลอดภัย (.msi)</strong></td>
      <td>ใช้ตัวติดตั้งมาตรฐาน Windows Installer (WiX Toolset v3.14) ลดปัญหา Antivirus บล็อก (False Positive)</td>
    </tr>
    <tr>
      <td><strong>🖥️ รองรับ 2 โหมด</strong></td>
      <td>มีทั้งโหมดหน้าต่างกราฟิก (<strong>GUI</strong>) และโหมดคำสั่ง (<strong>CLI</strong>) พร้อมทางลัดใน Start Menu</td>
    </tr>
    <tr>
      <td><strong>🔄 ทำงานอัตโนมัติ</strong></td>
      <td>เปิดโปรแกรมทันทีหลังติดตั้งเสร็จ และตั้งค่าเริ่มต้นทำงานอัตโนมัติทุกครั้งที่เปิดเครื่อง (Startup)</td>
    </tr>
  </tbody>
</table>

<hr />

<h2>📥 ขั้นตอนการติดตั้งสำหรับผู้ใช้งานทั่วไป</h2>
<ol>
  <li>
    ไปที่หน้า <a href="https://github.com/ssophosaiIT/printer_server_tcp-ip/releases/latest"><strong>GitHub Releases</strong></a> แล้วดาวน์โหลดไฟล์ติดตั้งนามสกุล <code>.msi</code> (เช่น <code>RustPrinterServer_v1.4.0_xxxx.msi</code>)
  </li>
  <li>
    ดับเบิลคลิกที่ไฟล์ <code>.msi</code> ที่ดาวน์โหลดมา
  </li>
  <li>
    หากระบบ Windows แสดงหน้าต่างขอสิทธิ์ผู้ดูแลระบบ (UAC / Administrator) ให้กด <strong>Yes</strong>
  </li>
  <li>
    กด <strong>Next</strong> ตามขั้นตอนบนหน้าจอ (ระบบจะติดตั้งไว้ที่ <code>C:\Users\&lt;ชื่อผู้ใช้&gt;\AppData\Roaming\RustPrinterServer</code> อัตโนมัติ)
  </li>
  <li>
    เมื่อกด <strong>Finish</strong> โปรแกรมจะเปิดทำงานขึ้นมาทันที
  </li>  
</ol>

<blockquote>
  <strong>💡 เคล็ดลับ (Pin to Start):</strong> หากต้องการปักหมุดโปรแกรมไว้หน้าหลัก Start Menu ให้กดปุ่ม Windows ค้นหา <code>Rust Printer Server (GUI)</code> จากนั้นคลิกขวาแล้วเลือก <strong>Pin to Start</strong>
  •
    <a href="https://github.com/ssophosaiIT/printer_server_tcp-ip/blob/main/rust_printer_server_v1.4.0_2steps_per_page_pbh.pdf">
      <strong>📄 ดาวน์โหลดคู่มือการใช้งาน (.pdf)</strong>
    </a>
</blockquote>

<hr />

<h2>🔐 การตรวจสอบความปลอดภัย (SHA-256)</h2>
<p>
  เพื่อป้องกันไฟล์ถูกดัดแปลงระหว่างการดาวน์โหลดหรือส่งต่อ สามารถตรวจสอบค่า Hash <strong>SHA-256</strong> ของไฟล์ <code>.msi</code> ใน PowerShell เทียบกับค่าที่ระบุไว้ในหน้า Release ได้ด้วยคำสั่ง:
</p>

<pre><code class="language-powershell">Get-FileHash -Path ".\RustPrinterServer_v1.4.0_*.msi" -Algorithm SHA256</code></pre>

<hr />

<h2>🗑️ การถอนการติดตั้ง</h2>
<p>
  เนื่องจากโปรแกรมใช้ตัวติดตั้งมาตรฐาน <code>.msi</code> จึงไม่มีไฟล์ <code>unins000.exe</code> สามารถถอนการติดตั้งได้ผ่านระบบของ Windows โดยตรง:
</p>
<ol>
  <li>เปิด <strong>Settings</strong> → <strong>Apps</strong> → <strong>Installed apps</strong></li>
  <li>ค้นหาคำว่า <strong><code>RustPrinterServer</code></strong></li>
  <li>คลิกจุดสามจุดด้านขวาแล้วเลือก <strong>Uninstall</strong></li>
</ol>

<hr />

<h2>👨‍💻 สำหรับผู้ดูแลระบบ / นักพัฒนา</h2>
<p>โครงสร้าง Repository นี้เปิดเป็นแบบ <strong>Read-only (Public)</strong> เพื่อให้หน่วยงานต่างๆ สามารถดาวน์โหลดไฟล์ติดตั้งได้อย่างปลอดภัย หากต้องการ Build ไฟล์ <code>.msi</code> จากซอร์สโค้ดด้วยตนเอง ต้องติดตั้ง Rust และ WiX Toolset v3.14 ก่อน:</p>

<pre><code class="language-powershell"># 1. คอมไพล์โปรแกรมโหมด Release และสร้างไฟล์ .msi
./build_release.ps1

# 2. ตรวจสอบไฟล์ผลลัพธ์ในโฟลเดอร์ application\
Get-ChildItem -Path "application\*.msi"</code></pre>

<hr />

<div align="center">
  <p>
    จัดทำโดย <strong>งานเทคโนโลยีสารสนเทศและคอมพิวเตอร์</strong><br />
    โรงพยาบาลพิบูลมังสาหาร (PBH) • จังหวัดอุบลราชธานี
  </p>
</div>
