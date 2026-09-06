#[cfg(not(windows))]
fn main() -> std::process::ExitCode {
  eprintln!("valvekiller only supports Windows.");
  std::process::ExitCode::FAILURE
}

#[cfg(windows)]
mod app {
  use std::ffi::c_void;
  use std::mem::transmute;
  use std::process::ExitCode;
  use std::ptr::{null, null_mut};

  type Handle = *mut c_void;
  type Hwnd = *mut c_void;
  type ThreadStart = unsafe extern "system" fn(*mut c_void) -> u32;

  const PROCESS_ACCESS: u32 = 0x043a;
  const MEM_COMMIT: u32 = 0x1000;
  const MEM_RESERVE: u32 = 0x2000;
  const MEM_DECOMMIT: u32 = 0x4000;
  const MEM_RELEASE: u32 = 0x8000;
  const PAGE_READWRITE: u32 = 0x04;

  #[link(name = "kernel32")]
  unsafe extern "system" {
    fn OpenProcess(desired_access: u32, inherit_handle: i32, process_id: u32) -> Handle;
    fn CloseHandle(handle: Handle) -> i32;
    fn VirtualAllocEx(process: Handle, address: *const c_void, size: usize, allocation_type: u32, protect: u32) -> *mut c_void;
    fn VirtualFreeEx(process: Handle, address: *mut c_void, size: usize, free_type: u32) -> i32;
    fn CreateRemoteThread(
      process: Handle,
      thread_attributes: *mut c_void,
      stack_size: usize,
      start_address: Option<ThreadStart>,
      parameter: *mut c_void,
      creation_flags: u32,
      thread_id: *mut u32,
    ) -> Handle;
  }

  #[link(name = "user32")]
  unsafe extern "system" {
    fn FindWindowA(class_name: *const i8, window_name: *const i8) -> Hwnd;
    fn GetWindowThreadProcessId(window: Hwnd, process_id: *mut u32) -> u32;
  }

  struct OwnedHandle(Handle);

  impl OwnedHandle {
    fn new(handle: Handle) -> Option<Self> {
      (!handle.is_null()).then_some(Self(handle))
    }

    fn raw(&self) -> Handle {
      self.0
    }
  }

  impl Drop for OwnedHandle {
    fn drop(&mut self) {
      unsafe {
        let _ = CloseHandle(self.0);
      }
    }
  }

  fn find_process_id() -> u32 {
    let mut process_id = 0;

    unsafe {
      let window = FindWindowA(b"Valve001\0".as_ptr().cast(), null());
      if !window.is_null() {
        GetWindowThreadProcessId(window, &mut process_id);
      }
    }

    process_id
  }

  pub fn main() -> ExitCode {
    let process_id = find_process_id();
    let Some(process) = OwnedHandle::new(unsafe { OpenProcess(PROCESS_ACCESS, 0, process_id) }) else {
      eprintln!("Could not find Valve001");
      return ExitCode::FAILURE;
    };

    let garbage = unsafe { VirtualAllocEx(process.raw(), null(), 0x100, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE) };

    if !garbage.is_null() {
      let start_address = Some(unsafe { transmute::<*mut c_void, ThreadStart>(garbage) });
      let _thread = OwnedHandle::new(unsafe { CreateRemoteThread(process.raw(), null_mut(), 0, start_address, garbage, 0, null_mut()) });

      unsafe {
        let _ = VirtualFreeEx(process.raw(), garbage, 0, MEM_DECOMMIT | MEM_RELEASE);
      }
    }

    ExitCode::SUCCESS
  }
}

#[cfg(windows)]
fn main() -> std::process::ExitCode {
  app::main()
}
