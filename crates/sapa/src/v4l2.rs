//! Small V4L2 capture layer: just enough to list formats and stream frames.
//!
//! The kernel structs are handled as byte buffers with fixed offsets (64-bit
//! layout), which keeps this file free of generated bindings.

use anyhow::{bail, Context, Result};
use std::fs::{File, OpenOptions};
use std::io;
use std::os::fd::{AsRawFd, RawFd};
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;
use std::time::{Duration, Instant};

const fn ioc(dir: u64, ty: u8, nr: u64, size: u64) -> u64 {
    (dir << 30) | (size << 16) | ((ty as u64) << 8) | nr
}
const VIDIOC_QUERYCAP: u64 = ioc(2, b'V', 0, 104);
const VIDIOC_ENUM_FMT: u64 = ioc(3, b'V', 2, 64);
const VIDIOC_S_FMT: u64 = ioc(3, b'V', 5, 208);
const VIDIOC_REQBUFS: u64 = ioc(3, b'V', 8, 20);
const VIDIOC_QUERYBUF: u64 = ioc(3, b'V', 9, 88);
const VIDIOC_QBUF: u64 = ioc(3, b'V', 15, 88);
const VIDIOC_DQBUF: u64 = ioc(3, b'V', 17, 88);
const VIDIOC_STREAMON: u64 = ioc(1, b'V', 18, 4);
const VIDIOC_STREAMOFF: u64 = ioc(1, b'V', 19, 4);
const VIDIOC_ENUM_FRAMESIZES: u64 = ioc(3, b'V', 74, 44);
const UVCIOC_CTRL_QUERY: u64 = ioc(3, b'u', 0x21, 16);

const CAP_VIDEO_CAPTURE: u32 = 0x1;
const BUF_TYPE_CAPTURE: u32 = 1;
const MEMORY_MMAP: u32 = 1;
const BUF_FLAG_ERROR: u32 = 0x40;

pub type FourCc = [u8; 4];

/// Pixel formats only infrared sensors use.
pub const IR_FORMATS: [FourCc; 4] = [*b"GREY", *b"Y10 ", *b"Y12 ", *b"Y16 "];

fn ioctl(fd: RawFd, req: u64, buf: &mut [u8]) -> io::Result<()> {
    loop {
        // SAFETY: every caller passes a buffer of exactly the size encoded in `req`.
        let r = unsafe { libc::ioctl(fd, req as _, buf.as_mut_ptr()) };
        if r >= 0 {
            return Ok(());
        }
        let e = io::Error::last_os_error();
        if e.kind() != io::ErrorKind::Interrupted {
            return Err(e);
        }
    }
}

fn put(b: &mut [u8], off: usize, v: u32) {
    b[off..off + 4].copy_from_slice(&v.to_ne_bytes());
}
fn get(b: &[u8], off: usize) -> u32 {
    u32::from_ne_bytes(b[off..off + 4].try_into().unwrap())
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Format {
    pub fourcc: FourCc,
    pub sizes: Vec<(u32, u32)>,
}

pub fn fourcc_name(f: FourCc) -> String {
    String::from_utf8_lossy(&f).trim_end().to_string()
}

pub struct Device {
    file: File,
}

impl Device {
    pub fn open(path: &Path) -> Result<Self> {
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .custom_flags(libc::O_NONBLOCK | libc::O_CLOEXEC)
            .open(path)
            .with_context(|| format!("open {}", path.display()))?;
        Ok(Self { file })
    }

    pub fn can_capture(&self) -> bool {
        let mut b = [0u8; 104];
        ioctl(self.fd(), VIDIOC_QUERYCAP, &mut b).is_ok() && get(&b, 88) & CAP_VIDEO_CAPTURE != 0
    }

    pub fn formats(&self) -> Vec<Format> {
        let mut out = Vec::new();
        for i in 0..64 {
            let mut b = [0u8; 64];
            put(&mut b, 0, i);
            put(&mut b, 4, BUF_TYPE_CAPTURE);
            if ioctl(self.fd(), VIDIOC_ENUM_FMT, &mut b).is_err() {
                break;
            }
            let fourcc: FourCc = b[44..48].try_into().unwrap();
            let mut sizes = Vec::new();
            for j in 0..64 {
                let mut s = [0u8; 44];
                put(&mut s, 0, j);
                s[4..8].copy_from_slice(&fourcc);
                if ioctl(self.fd(), VIDIOC_ENUM_FRAMESIZES, &mut s).is_err() {
                    break;
                }
                // Discrete sizes only; stepwise ranges do not occur on UVC cameras.
                if get(&s, 8) == 1 {
                    sizes.push((get(&s, 12), get(&s, 16)));
                }
            }
            out.push(Format { fourcc, sizes });
        }
        out
    }

    fn fd(&self) -> RawFd {
        self.file.as_raw_fd()
    }

    /// One UVC extension unit request (`UVCIOC_CTRL_QUERY`).
    pub fn xu_query(&self, unit: u8, selector: u8, query: u8, data: &mut [u8]) -> io::Result<()> {
        #[repr(C)]
        struct Query {
            unit: u8,
            selector: u8,
            query: u8,
            size: u16,
            data: *mut u8,
        }
        let size = u16::try_from(data.len()).map_err(|_| io::ErrorKind::InvalidInput)?;
        let mut q = Query { unit, selector, query, size, data: data.as_mut_ptr() };
        // SAFETY: `q` matches struct uvc_xu_control_query and `data` outlives the call.
        let r = unsafe { libc::ioctl(self.fd(), UVCIOC_CTRL_QUERY as _, &mut q) };
        if r < 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(())
    }

    /// Configures the device and starts streaming.
    pub fn stream(self, fourcc: FourCc, width: u32, height: u32) -> Result<Stream> {
        let mut f = [0u8; 208];
        put(&mut f, 0, BUF_TYPE_CAPTURE);
        put(&mut f, 8, width);
        put(&mut f, 12, height);
        f[16..20].copy_from_slice(&fourcc);
        put(&mut f, 20, 1);
        ioctl(self.fd(), VIDIOC_S_FMT, &mut f).context("set video format")?;
        if f[16..20] != fourcc {
            bail!("camera refused pixel format {}", fourcc_name(fourcc));
        }
        let (width, height, stride) = (get(&f, 8), get(&f, 12), get(&f, 24));

        let mut r = [0u8; 20];
        put(&mut r, 0, 4);
        put(&mut r, 4, BUF_TYPE_CAPTURE);
        put(&mut r, 8, MEMORY_MMAP);
        ioctl(self.fd(), VIDIOC_REQBUFS, &mut r).context("request video buffers")?;
        let mut s = Stream { dev: self, fourcc, width, height, stride, maps: Vec::new() };
        for i in 0..get(&r, 0) {
            let mut b = buffer(i);
            ioctl(s.dev.fd(), VIDIOC_QUERYBUF, &mut b).context("query video buffer")?;
            let (off, len) = (get(&b, 64), get(&b, 72) as usize);
            // SAFETY: offset and length come from the driver; the result is checked.
            let ptr = unsafe {
                libc::mmap(std::ptr::null_mut(), len, libc::PROT_READ, libc::MAP_SHARED, s.dev.fd(), off as _)
            };
            if ptr == libc::MAP_FAILED {
                bail!("map video buffer: {}", io::Error::last_os_error());
            }
            s.maps.push((ptr as *const u8, len));
            ioctl(s.dev.fd(), VIDIOC_QBUF, &mut b).context("queue video buffer")?;
        }
        ioctl(s.dev.fd(), VIDIOC_STREAMON, &mut BUF_TYPE_CAPTURE.to_ne_bytes()).context("start video stream")?;
        Ok(s)
    }
}

fn buffer(index: u32) -> [u8; 88] {
    let mut b = [0u8; 88];
    put(&mut b, 0, index);
    put(&mut b, 4, BUF_TYPE_CAPTURE);
    put(&mut b, 60, MEMORY_MMAP);
    b
}

/// An 8-bit greyscale picture.
#[derive(Clone, Debug)]
pub struct Gray {
    pub w: usize,
    pub h: usize,
    pub px: Vec<u8>,
}

impl Gray {
    pub fn mean(&self) -> f32 {
        let mut sum = 0u64;
        let mut n = 0u64;
        for p in self.px.iter().step_by(7) {
            sum += *p as u64;
            n += 1;
        }
        sum as f32 / n.max(1) as f32
    }

    /// Mean brightness inside a rectangle, clipped to the picture.
    pub fn mean_in(&self, x: f32, y: f32, w: f32, h: f32) -> f32 {
        let (x0, y0) = (x.max(0.0) as usize, y.max(0.0) as usize);
        let (x1, y1) = (((x + w).max(0.0) as usize).min(self.w), ((y + h).max(0.0) as usize).min(self.h));
        let mut sum = 0u64;
        let mut n = 0u64;
        for row in y0..y1 {
            for p in self.px[row * self.w..(row + 1) * self.w].get(x0..x1).unwrap_or(&[]) {
                sum += *p as u64;
                n += 1;
            }
        }
        sum as f32 / n.max(1) as f32
    }
}

pub struct Stream {
    pub dev: Device,
    pub fourcc: FourCc,
    pub width: u32,
    pub height: u32,
    stride: u32,
    maps: Vec<(*const u8, usize)>,
}

// SAFETY: the mappings belong to this stream alone and are only read.
unsafe impl Send for Stream {}

impl Stream {
    /// Waits for the next intact frame.
    pub fn frame(&mut self, timeout: Duration) -> Result<Gray> {
        let end = Instant::now() + timeout;
        loop {
            let left = end.saturating_duration_since(Instant::now());
            if left.is_zero() {
                bail!("the camera sent no picture");
            }
            let mut p = libc::pollfd { fd: self.dev.fd(), events: libc::POLLIN, revents: 0 };
            // SAFETY: one valid pollfd.
            let r = unsafe { libc::poll(&mut p, 1, left.as_millis().max(1) as i32) };
            if r < 0 && io::Error::last_os_error().kind() != io::ErrorKind::Interrupted {
                bail!("wait for camera: {}", io::Error::last_os_error());
            }
            if r <= 0 {
                continue;
            }
            if p.revents & (libc::POLLERR | libc::POLLHUP) != 0 && p.revents & libc::POLLIN == 0 {
                bail!("the camera went away");
            }
            let mut b = buffer(0);
            match ioctl(self.dev.fd(), VIDIOC_DQBUF, &mut b) {
                Ok(()) => {}
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => continue,
                Err(e) => bail!("read frame: {e}"),
            }
            let (index, used, flags) = (get(&b, 0), get(&b, 8) as usize, get(&b, 12));
            let frame = if flags & BUF_FLAG_ERROR == 0 { self.decode(index as usize, used) } else { None };
            let mut q = buffer(index);
            ioctl(self.dev.fd(), VIDIOC_QBUF, &mut q).context("requeue video buffer")?;
            if let Some(g) = frame {
                return Ok(g);
            }
        }
    }

    fn decode(&self, index: usize, used: usize) -> Option<Gray> {
        let (ptr, len) = *self.maps.get(index)?;
        // SAFETY: the driver wrote `used` bytes into this mapping and we own the buffer until QBUF.
        let data = unsafe { std::slice::from_raw_parts(ptr, used.min(len)) };
        to_gray(data, self.fourcc, self.width as usize, self.height as usize, self.stride as usize)
    }
}

impl Drop for Stream {
    fn drop(&mut self) {
        let _ = ioctl(self.dev.fd(), VIDIOC_STREAMOFF, &mut BUF_TYPE_CAPTURE.to_ne_bytes());
        for (ptr, len) in &self.maps {
            // SAFETY: mapped in `Device::stream` with this length.
            unsafe { libc::munmap(*ptr as *mut _, *len) };
        }
    }
}

/// Converts a raw frame to 8-bit grey. `None` when the frame is truncated or not decodable.
pub fn to_gray(data: &[u8], fourcc: FourCc, w: usize, h: usize, stride: usize) -> Option<Gray> {
    let mut px = Vec::with_capacity(w * h);
    let (bytes, pick): (usize, fn(&[u8]) -> u8) = match &fourcc {
        b"GREY" | b"NV12" => (1, |p| p[0]),
        b"YUYV" => (2, |p| p[0]),
        b"Y10 " => (2, |p| (u16::from_le_bytes([p[0], p[1]]) >> 2).min(255) as u8),
        b"Y12 " => (2, |p| (u16::from_le_bytes([p[0], p[1]]) >> 4).min(255) as u8),
        b"Y16 " => (2, |p| p[1]),
        _ => return None,
    };
    let stride = stride.max(w * bytes);
    for row in 0..h {
        let line = data.get(row * stride..row * stride + w * bytes)?;
        px.extend(line.chunks_exact(bytes).map(pick));
    }
    Some(Gray { w, h, px })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_padded_grey_rows() {
        let g = to_gray(&[1, 2, 9, 3, 4, 9], *b"GREY", 2, 2, 3).unwrap();
        assert_eq!(g.px, [1, 2, 3, 4]);
    }

    #[test]
    fn scales_ten_bit_and_takes_luma() {
        assert_eq!(to_gray(&[0xff, 0x03, 0, 0], *b"Y10 ", 2, 1, 4).unwrap().px, [255, 0]);
        assert_eq!(to_gray(&[7, 128, 8, 128], *b"YUYV", 2, 1, 4).unwrap().px, [7, 8]);
    }

    #[test]
    fn rejects_truncated_and_unknown_frames() {
        assert!(to_gray(&[0; 3], *b"GREY", 2, 2, 2).is_none());
        assert!(to_gray(&[0; 64], *b"MJPG", 2, 2, 2).is_none());
    }
}
