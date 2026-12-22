//! Nonblocking CEC routing observation; keys remain exclusively in kernel RC.
use std::{
    fs::{File, OpenOptions},
    io,
    os::{fd::AsRawFd, unix::fs::OpenOptionsExt},
    path::Path,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    Selected,
    Away,
    Changed,
}
#[repr(C)]
#[derive(Default)]
struct Message {
    tx_ts: u64,
    rx_ts: u64,
    len: u32,
    timeout: u32,
    sequence: u32,
    flags: u32,
    msg: [u8; 16],
    reply: u8,
    rx_status: u8,
    tx_status: u8,
    arb_lost: u8,
    nack: u8,
    low_drive: u8,
    error: u8,
}
#[repr(C)]
#[derive(Default)]
struct StateEvent {
    ts: u64,
    event: u32,
    flags: u32,
    raw: [u32; 16],
}
const SET_MODE: libc::c_ulong = 0x4004_6109;
const RECEIVE: libc::c_ulong = 0xc038_6106;
const DEQUEUE: libc::c_ulong = 0xc050_6107;

fn decode(bytes: &[u8], own: u16, mask: u16) -> Option<Event> {
    if bytes.len() < 2 {
        return None;
    }
    let from = bytes[0] >> 4;
    let to = bytes[0] & 15;
    if from == 15 || mask & (1 << from) != 0 {
        return None;
    }
    let path = |a: u8, b: u8| u16::from_be_bytes([a, b]);
    match (from, to, bytes[1], bytes.len()) {
        (0, 15, 0x86 | 0x81, 4) => Some(if path(bytes[2], bytes[3]) == own {
            Event::Selected
        } else {
            Event::Away
        }),
        (0, 15, 0x80, 6) => Some(if path(bytes[4], bytes[5]) == own {
            Event::Selected
        } else {
            Event::Away
        }),
        (_, 15, 0x82, 4) if path(bytes[2], bytes[3]) != own => Some(Event::Away),
        (0, _, 0x36, 2) if to == 15 || mask & (1 << to) != 0 => Some(Event::Away),
        (0, _, 0x90, 3) if (to == 15 || mask & (1 << to) != 0) && matches!(bytes[2], 1 | 3) => {
            Some(Event::Away)
        }
        _ => None,
    }
}
fn monotonic_ns() -> u64 {
    let mut stamp = libc::timespec {
        tv_sec: 0,
        tv_nsec: 0,
    };
    // CLOCK_MONOTONIC is also the clock used by Linux CEC rx_ts.
    if unsafe { libc::clock_gettime(libc::CLOCK_MONOTONIC, &mut stamp) } != 0 {
        return 0;
    }
    (stamp.tv_sec as u64)
        .saturating_mul(1_000_000_000)
        .saturating_add(stamp.tv_nsec as u64)
}
pub struct Observer {
    file: File,
    physical: u16,
    logical: u16,
}
impl Observer {
    pub fn open(path: &Path, physical: u16, logical: u16) -> io::Result<Self> {
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .custom_flags(libc::O_NONBLOCK)
            .open(path)?;
        let mode: u32 = 0x11; // Normal initiator + nonexclusive follower, never passthrough/monitor.
                              // The UAPI argument has exactly the u32 layout required by CEC_S_MODE.
        if unsafe { libc::ioctl(file.as_raw_fd(), SET_MODE, &mode) } < 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(Self {
            file,
            physical,
            logical,
        })
    }
    pub fn poll(&mut self) -> io::Result<Vec<Event>> {
        let mut events = vec![];
        for _ in 0..32 {
            let mut event = StateEvent::default();
            // Both repr(C) UAPI structures live for the complete synchronous ioctl.
            if unsafe { libc::ioctl(self.file.as_raw_fd(), DEQUEUE, &mut event) } < 0 {
                let error = io::Error::last_os_error();
                if error.kind() == io::ErrorKind::WouldBlock {
                    break;
                }
                return Err(error);
            }
            let bytes = event.raw[0].to_ne_bytes();
            let physical = u16::from_ne_bytes([bytes[0], bytes[1]]);
            let logical = u16::from_ne_bytes([bytes[2], bytes[3]]);
            if event.event == 2
                || (event.event == 1 && (physical != self.physical || logical != self.logical))
            {
                events.push(Event::Changed);
            }
        }
        for _ in 0..64 {
            let mut message = Message::default();
            if unsafe { libc::ioctl(self.file.as_raw_fd(), RECEIVE, &mut message) } < 0 {
                let error = io::Error::last_os_error();
                if error.kind() == io::ErrorKind::WouldBlock {
                    break;
                }
                return Err(error);
            }
            let now = monotonic_ns();
            if message.sequence != 0
                || message.tx_status != 0
                || message.rx_status != 1
                || message.len > 16
                || message.rx_ts == 0
                || now < message.rx_ts
                || now - message.rx_ts > 2_000_000_000
            {
                continue;
            }
            if let Some(event) = decode(
                &message.msg[..message.len as usize],
                self.physical,
                self.logical,
            ) {
                events.push(event);
            }
        }
        Ok(events)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn uapi_layouts_match_linux_64_bit_headers() {
        assert_eq!(std::mem::size_of::<Message>(), 56);
        assert_eq!(std::mem::size_of::<StateEvent>(), 80);
    }
    #[test]
    fn only_routing_and_standby_are_observed_never_keys_or_untrusted_selection() {
        assert_eq!(
            decode(&[0x0f, 0x86, 0x10, 0x00], 0x1000, 0x100),
            Some(Event::Selected)
        );
        assert_eq!(
            decode(&[0x0f, 0x80, 0x20, 0x00, 0x10, 0x00], 0x1000, 0x100),
            Some(Event::Selected)
        );
        assert_eq!(
            decode(&[0x0f, 0x86, 0x20, 0x00], 0x1000, 0x100),
            Some(Event::Away)
        );
        for bytes in [
            &[0x08, 0x44, 0x01][..],
            &[0x0f, 0x45],
            &[0x4f, 0x86, 0x10, 0x00],
            &[0x0f, 0x90, 0],
            &[0x0f, 0x86],
        ] {
            assert_eq!(decode(bytes, 0x1000, 0x100), None);
        }
        assert_eq!(decode(&[0x0f, 0x36], 0x1000, 0x100), Some(Event::Away));
        assert_eq!(
            decode(&[0x4f, 0x82, 0x20, 0x00], 0x1000, 0x100),
            Some(Event::Away)
        );
        assert_eq!(
            decode(&[0x0f, 0x82, 0, 0], 0x1000, 0x100),
            Some(Event::Away)
        );
    }
}
