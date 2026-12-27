use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use std::ptr;
use windows_sys::Win32::Foundation::{GetLastError, HANDLE};
use windows_sys::Win32::Graphics::Printing::{
    ClosePrinter, EndDocPrinter, EndPagePrinter, StartDocPrinterW, StartPagePrinter, WritePrinter,
    DOC_INFO_1W,
};

// เรียก OpenPrinterW จาก winspool.drv โดยตรง (แก้ปัญหา E0432 ใน windows-sys 0.52)
#[link(name = "winspool")]
extern "system" {
    fn OpenPrinterW(
        pPrinterName: *mut u16,
        phPrinter: *mut HANDLE,
        pDefault: *const std::ffi::c_void,
    ) -> i32;
}

fn to_wide_null(s: &str) -> Vec<u16> {
    OsStr::new(s)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect()
}

pub fn send_raw_to_printer(printer_name: &str, data: &[u8]) -> Result<usize, String> {
    let mut wide_printer = to_wide_null(printer_name);
    let mut wide_doc_name = to_wide_null("Rust Remote Print Job");
    let mut wide_datatype = to_wide_null("RAW");

    let mut handle: HANDLE = 0;

    unsafe {
        if OpenPrinterW(wide_printer.as_mut_ptr(), &mut handle, ptr::null()) == 0 {
            return Err(format!("OpenPrinterW failed (Error Code: {})", GetLastError()));
        }

        let doc_info = DOC_INFO_1W {
            pDocName: wide_doc_name.as_mut_ptr(),
            pOutputFile: ptr::null_mut(),
            pDatatype: wide_datatype.as_mut_ptr(),
        };

        if StartDocPrinterW(handle, 1, &doc_info) == 0 {
            let err = GetLastError();
            ClosePrinter(handle);
            return Err(format!("StartDocPrinterW failed (Error Code: {})", err));
        }

        if StartPagePrinter(handle) == 0 {
            let err = GetLastError();
            EndDocPrinter(handle);
            ClosePrinter(handle);
            return Err(format!("StartPagePrinter failed (Error Code: {})", err));
        }

        let mut bytes_written: u32 = 0;
        let write_ok = WritePrinter(
            handle,
            data.as_ptr() as *const _,
            data.len() as u32,
            &mut bytes_written,
        );
        let write_err = GetLastError();

        EndPagePrinter(handle);
        EndDocPrinter(handle);
        ClosePrinter(handle);

        if write_ok == 0 {
            return Err(format!("WritePrinter failed (Error Code: {})", write_err));
        }

        Ok(bytes_written as usize)
    }
}