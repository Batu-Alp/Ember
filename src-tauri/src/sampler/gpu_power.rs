//! Windows device power state (D0 = on, D3 = off) of the NVIDIA GPU.
//!
//! On Optimus laptops the NVIDIA GPU is switched off (D3) when idle. NVML then returns garbage
//! (temperature 0, "internal driver error" for load), and calling NVML risks waking the GPU.
//! So the sampler asks Windows first and skips NVML while the GPU is off. Reading the PnP power
//! state does not wake the device.

use windows::core::PCWSTR;
use windows::Win32::Devices::DeviceAndDriverInstallation::{
    CM_Get_DevNode_PropertyW, SetupDiDestroyDeviceInfoList, SetupDiEnumDeviceInfo,
    SetupDiGetClassDevsW, SetupDiGetDeviceRegistryPropertyW, CR_SUCCESS, DIGCF_PRESENT,
    GUID_DEVCLASS_DISPLAY, SPDRP_HARDWAREID, SP_DEVINFO_DATA,
};
use windows::Win32::Devices::Properties::{DEVPKEY_Device_PowerData, DEVPROPTYPE};

/// PCI vendor ID of NVIDIA.
const NVIDIA_VENDOR: &str = "VEN_10DE";
/// `DEVICE_POWER_STATE` values.
const POWER_D0: u32 = 1;

pub struct GpuPower {
    devinst: u32,
}

impl GpuPower {
    /// Finds the first present NVIDIA display adapter. `None` if there is none.
    pub fn find_nvidia() -> Option<Self> {
        unsafe {
            let set = SetupDiGetClassDevsW(Some(&GUID_DEVCLASS_DISPLAY), PCWSTR::null(), None, DIGCF_PRESENT).ok()?;
            let mut found = None;
            for i in 0.. {
                let mut data = SP_DEVINFO_DATA {
                    cbSize: size_of::<SP_DEVINFO_DATA>() as u32,
                    ..Default::default()
                };
                if SetupDiEnumDeviceInfo(set, i, &mut data).is_err() {
                    break;
                }
                let mut buf = [0u8; 1024];
                if SetupDiGetDeviceRegistryPropertyW(set, &data, SPDRP_HARDWAREID, None, Some(&mut buf), None).is_ok() {
                    let ids = utf16_bytes_to_string(&buf);
                    if ids.to_ascii_uppercase().contains(NVIDIA_VENDOR) {
                        found = Some(Self { devinst: data.DevInst });
                        break;
                    }
                }
            }
            let _ = SetupDiDestroyDeviceInfoList(set);
            found
        }
    }

    /// `Some(true)` = D0 (on), `Some(false)` = D1–D3 (off / power saving), `None` = unknown.
    pub fn is_on(&self) -> Option<bool> {
        // CM_POWER_DATA: { PD_Size: u32, PD_MostRecentPowerState: u32, ... } (56 bytes).
        let mut buf = [0u8; 64];
        let mut size = buf.len() as u32;
        let mut ty = DEVPROPTYPE::default();
        let cr = unsafe {
            CM_Get_DevNode_PropertyW(self.devinst, &DEVPKEY_Device_PowerData, &mut ty, Some(buf.as_mut_ptr()), &mut size, 0)
        };
        if cr != CR_SUCCESS || size < 8 {
            return None;
        }
        let state = u32::from_le_bytes([buf[4], buf[5], buf[6], buf[7]]);
        Some(state == POWER_D0)
    }
}

/// REG_MULTI_SZ (UTF-16LE bytes) → one string with the IDs separated by spaces.
fn utf16_bytes_to_string(buf: &[u8]) -> String {
    let wide: Vec<u16> = buf.as_chunks::<2>().0.iter().map(|c| u16::from_le_bytes(*c)).collect();
    String::from_utf16_lossy(&wide).replace('\0', " ")
}
