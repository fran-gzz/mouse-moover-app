#![allow(non_snake_case)]

use std::mem::size_of;
use std::thread::sleep;
use std::time::Duration;

use winapi::shared::minwindef::{DWORD, UINT};
use winapi::shared::windef::POINT;
use winapi::um::sysinfoapi::GetTickCount;
use winapi::um::winbase::SetThreadExecutionState;
use winapi::um::winnt::{ES_CONTINUOUS, ES_DISPLAY_REQUIRED, ES_SYSTEM_REQUIRED};
use winapi::um::winuser::{
    CloseDesktop, GetCursorPos, GetLastInputInfo, OpenInputDesktop, SendInput, SetCursorPos,
    DESKTOP_SWITCHDESKTOP, INPUT, INPUT_KEYBOARD, INPUT_MOUSE, KEYBDINPUT, KEYEVENTF_KEYUP,
    LASTINPUTINFO, MOUSEINPUT, MOUSEEVENTF_MOVE, VK_F15,
};

pub fn idle_seconds() -> u64 {
    unsafe {
        let mut info: LASTINPUTINFO = std::mem::zeroed();
        info.cbSize = size_of::<LASTINPUTINFO>() as UINT;
        if GetLastInputInfo(&mut info) == 0 {
            return 0;
        }
        let now = GetTickCount();
        let idle_ms = now.wrapping_sub(info.dwTime);
        (idle_ms / 1000) as u64
    }
}

pub fn session_locked() -> bool {
    unsafe {
        let desk = OpenInputDesktop(0, 0, DESKTOP_SWITCHDESKTOP);
        if desk.is_null() {
            return true;
        }
        CloseDesktop(desk);
        false
    }
}

pub fn set_execution_state(keep_screen: bool) {
    unsafe {
        let mut flags: DWORD = ES_CONTINUOUS | ES_SYSTEM_REQUIRED;
        if keep_screen {
            flags |= ES_DISPLAY_REQUIRED;
        }
        SetThreadExecutionState(flags);
    }
}

pub fn release_execution_state() {
    unsafe {
        SetThreadExecutionState(ES_CONTINUOUS);
    }
}

fn mouse_move(dx: i32, dy: i32) -> INPUT {
    let mut input: INPUT = unsafe { std::mem::zeroed() };
    input.type_ = INPUT_MOUSE;
    unsafe {
        *input.u.mi_mut() = MOUSEINPUT {
            dx,
            dy,
            mouseData: 0,
            dwFlags: MOUSEEVENTF_MOVE,
            time: 0,
            dwExtraInfo: 0,
        };
    }
    input
}

fn key_input(vk: u16, flags: u32) -> INPUT {
    let mut input: INPUT = unsafe { std::mem::zeroed() };
    input.type_ = INPUT_KEYBOARD;
    unsafe {
        *input.u.ki_mut() = KEYBDINPUT {
            wVk: vk,
            wScan: 0,
            dwFlags: flags,
            time: 0,
            dwExtraInfo: 0,
        };
    }
    input
}

fn send(inputs: &[INPUT]) -> bool {
    unsafe {
        SendInput(
            inputs.len() as UINT,
            inputs.as_ptr() as *mut INPUT,
            size_of::<INPUT>() as i32,
        ) == inputs.len() as UINT
    }
}

pub fn jiggle() -> bool {
    let mut origin: POINT = unsafe { std::mem::zeroed() };
    let have_pos = unsafe { GetCursorPos(&mut origin) } != 0;

    let ok1 = send(&[mouse_move(2, 0)]);
    sleep(Duration::from_millis(120));
    let ok2 = send(&[mouse_move(-2, 0)]);

    if have_pos {
        unsafe {
            SetCursorPos(origin.x, origin.y);
        }
    }

    ok1 && ok2
}

pub fn press_f15() -> bool {
    let down = key_input(VK_F15 as u16, 0);
    let up = key_input(VK_F15 as u16, KEYEVENTF_KEYUP);
    send(&[down, up])
}
