//! Local device description for the Windows desktop shell.

pub(super) const PLATFORM: &str = "win32";

pub(super) fn app_arch() -> &'static str {
    match std::env::consts::ARCH {
        "x86_64" => "x64",
        "aarch64" => "arm64",
        "x86" => "ia32",
        other => other,
    }
}

pub(super) fn read_device_info() -> String {
    let mut fields = vec![format!("platform={PLATFORM}")];
    let os = crate::update_eligibility::windows_release()
        .ok()
        .flatten()
        .map(|version| version.to_string());
    append(&mut fields, "os", os);
    fields.push(format!("app_arch={}", app_arch()));
    append(&mut fields, "cpu", first_cpu_model());
    append(&mut fields, "memory_gib", total_memory_gib());
    fields.join("; ")
}

fn append(fields: &mut Vec<String>, name: &str, value: Option<String>) {
    if let Some(value) = value.filter(|value| !value.is_empty()) {
        fields.push(format!("{name}={value}"));
    }
}

fn total_memory_gib() -> Option<String> {
    use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};

    let mut status = MEMORYSTATUSEX {
        dwLength: std::mem::size_of::<MEMORYSTATUSEX>() as u32,
        ..Default::default()
    };
    // The initialized structure and its length field describe the output buffer.
    if unsafe { GlobalMemoryStatusEx(&mut status) } == 0 {
        return None;
    }
    // Round to the nearest tenth with ties upward, as Number.toFixed does here.
    const GIB: u128 = 1024 * 1024 * 1024;
    let tenths = (u128::from(status.ullTotalPhys) * 10 + GIB / 2) / GIB;
    Some(format!("{}.{}", tenths / 10, tenths % 10))
}

fn first_cpu_model() -> Option<String> {
    use windows_sys::Win32::System::Registry::{RegGetValueW, HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ};

    let key: Vec<_> = r"HARDWARE\DESCRIPTION\System\CentralProcessor\0"
        .encode_utf16()
        .chain([0])
        .collect();
    let name: Vec<_> = "ProcessorNameString".encode_utf16().chain([0]).collect();
    let mut buffer = [0_u16; 256];
    let mut bytes = std::mem::size_of_val(&buffer) as u32;
    // Both names are terminated and bytes specifies the full writable buffer.
    let status = unsafe {
        RegGetValueW(
            HKEY_LOCAL_MACHINE,
            key.as_ptr(),
            name.as_ptr(),
            RRF_RT_REG_SZ,
            std::ptr::null_mut(),
            buffer.as_mut_ptr().cast(),
            &mut bytes,
        )
    };
    if status != 0 {
        return None;
    }
    let value = buffer.get(..bytes as usize / 2)?;
    let end = value.iter().position(|unit| *unit == 0)?;
    String::from_utf16(&value[..end]).ok()
}
