use jni::objects::{JClass, JString};
use jni::sys::{jboolean, jint, jstring, JNI_FALSE, JNI_TRUE};
use jni::JNIEnv;
use std::net::{SocketAddr, UdpSocket};
use std::sync::{Mutex, OnceLock};

struct UdpSession {
    socket: UdpSocket,
    target: SocketAddr,
    tag: [u8; 8],
}

static UDP_SESSION: OnceLock<Mutex<Option<UdpSession>>> = OnceLock::new();

pub fn core_version_label() -> String {
    format!("v{} · Rust ARM64", env!("CARGO_PKG_VERSION"))
}

pub fn decode_tag_hex(hex: &str) -> Option<[u8; 8]> {
    let clean = hex.trim();
    if clean.len() != 16 {
        return None;
    }
    let mut out = [0u8; 8];
    for (i, slot) in out.iter_mut().enumerate() {
        let pair = &clean[i * 2..i * 2 + 2];
        *slot = u8::from_str_radix(pair, 16).ok()?;
    }
    Some(out)
}

pub fn build_udp_xy(tag: [u8; 8], opcode: u8, dx: i16, dy: i16) -> [u8; 13] {
    let mut pkt = [0u8; 13];
    pkt[..8].copy_from_slice(&tag);
    pkt[8] = opcode;
    pkt[9..11].copy_from_slice(&dx.to_be_bytes());
    pkt[11..13].copy_from_slice(&dy.to_be_bytes());
    pkt
}

pub fn build_udp_button(tag: [u8; 8], opcode: u8, btn: u8) -> [u8; 10] {
    let mut pkt = [0u8; 10];
    pkt[..8].copy_from_slice(&tag);
    pkt[8] = opcode;
    pkt[9] = btn;
    pkt
}

fn send_xy(opcode: u8, dx: i32, dy: i32) -> bool {
    let lock = UDP_SESSION.get_or_init(|| Mutex::new(None));
    let Ok(guard) = lock.lock() else {
        return false;
    };
    let Some(sess) = guard.as_ref() else {
        return false;
    };
    let cdx = dx.clamp(i16::MIN as i32, i16::MAX as i32) as i16;
    let cdy = dy.clamp(i16::MIN as i32, i16::MAX as i32) as i16;
    let pkt = build_udp_xy(sess.tag, opcode, cdx, cdy);
    sess.socket.send_to(&pkt, sess.target).is_ok()
}

fn send_button(opcode: u8, btn: i32) -> bool {
    let lock = UDP_SESSION.get_or_init(|| Mutex::new(None));
    let Ok(guard) = lock.lock() else {
        return false;
    };
    let Some(sess) = guard.as_ref() else {
        return false;
    };
    let code = btn.clamp(0, 255) as u8;
    let pkt = build_udp_button(sess.tag, opcode, code);
    sess.socket.send_to(&pkt, sess.target).is_ok()
}

#[no_mangle]
#[allow(non_snake_case)]
pub extern "system" fn Java_org_macaos_connect_NativeCore_coreVersion(
    env: JNIEnv,
    _class: JClass,
) -> jstring {
    env.new_string(core_version_label())
        .map(|s| s.into_raw())
        .unwrap_or(std::ptr::null_mut())
}

#[no_mangle]
#[allow(non_snake_case)]
pub extern "system" fn Java_org_macaos_connect_NativeCore_sanitizeFilename(
    mut env: JNIEnv,
    _class: JClass,
    input: JString,
) -> jstring {
    let raw: String = env.get_string(&input).map(|s| s.into()).unwrap_or_default();
    let clean = maca_connect_proto::sanitize_filename(&raw).unwrap_or_default();
    env.new_string(clean)
        .map(|s| s.into_raw())
        .unwrap_or(std::ptr::null_mut())
}

#[no_mangle]
#[allow(non_snake_case)]
pub extern "system" fn Java_org_macaos_connect_NativeCore_isValidHttpUrl(
    mut env: JNIEnv,
    _class: JClass,
    input: JString,
) -> jboolean {
    let raw: String = env.get_string(&input).map(|s| s.into()).unwrap_or_default();
    if maca_connect_proto::is_valid_http_url(&raw) {
        JNI_TRUE
    } else {
        JNI_FALSE
    }
}

#[no_mangle]
#[allow(non_snake_case)]
pub extern "system" fn Java_org_macaos_connect_NativeCore_udpConfigure(
    mut env: JNIEnv,
    _class: JClass,
    host: JString,
    port: jint,
    tag_hex: JString,
) -> jboolean {
    let host_str: String = env.get_string(&host).map(|s| s.into()).unwrap_or_default();
    let tag_str: String = env.get_string(&tag_hex).map(|s| s.into()).unwrap_or_default();
    let Some(tag) = decode_tag_hex(&tag_str) else {
        return JNI_FALSE;
    };
    let Ok(port_u16) = u16::try_from(port) else {
        return JNI_FALSE;
    };
    let Ok(target) = format!("{}:{}", host_str.trim(), port_u16).parse::<SocketAddr>() else {
        return JNI_FALSE;
    };
    let Ok(socket) = UdpSocket::bind("0.0.0.0:0") else {
        return JNI_FALSE;
    };
    let _ = socket.set_nonblocking(true);

    let lock = UDP_SESSION.get_or_init(|| Mutex::new(None));
    if let Ok(mut guard) = lock.lock() {
        *guard = Some(UdpSession {
            socket,
            target,
            tag,
        });
        JNI_TRUE
    } else {
        JNI_FALSE
    }
}

#[no_mangle]
#[allow(non_snake_case)]
pub extern "system" fn Java_org_macaos_connect_NativeCore_udpMove(
    _env: JNIEnv,
    _class: JClass,
    dx: jint,
    dy: jint,
) -> jboolean {
    if send_xy(0x01, dx, dy) { JNI_TRUE } else { JNI_FALSE }
}

#[no_mangle]
#[allow(non_snake_case)]
pub extern "system" fn Java_org_macaos_connect_NativeCore_udpScroll(
    _env: JNIEnv,
    _class: JClass,
    dx: jint,
    dy: jint,
) -> jboolean {
    if send_xy(0x02, dx, dy) { JNI_TRUE } else { JNI_FALSE }
}

#[no_mangle]
#[allow(non_snake_case)]
pub extern "system" fn Java_org_macaos_connect_NativeCore_udpClick(
    _env: JNIEnv,
    _class: JClass,
    button_code: jint,
) -> jboolean {
    if send_button(0x03, button_code) { JNI_TRUE } else { JNI_FALSE }
}

#[no_mangle]
#[allow(non_snake_case)]
pub extern "system" fn Java_org_macaos_connect_NativeCore_udpButtonDown(
    _env: JNIEnv,
    _class: JClass,
    button_code: jint,
) -> jboolean {
    if send_button(0x04, button_code) { JNI_TRUE } else { JNI_FALSE }
}

#[no_mangle]
#[allow(non_snake_case)]
pub extern "system" fn Java_org_macaos_connect_NativeCore_udpButtonUp(
    _env: JNIEnv,
    _class: JClass,
    button_code: jint,
) -> jboolean {
    if send_button(0x05, button_code) { JNI_TRUE } else { JNI_FALSE }
}

#[no_mangle]
#[allow(non_snake_case)]
pub extern "system" fn Java_org_macaos_connect_NativeCore_udpClose(
    _env: JNIEnv,
    _class: JClass,
) {
    if let Some(lock) = UDP_SESSION.get() {
        if let Ok(mut guard) = lock.lock() {
            *guard = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_udp_move_and_click_matching_daemon() {
        let tag = decode_tag_hex("0123456789abcdef").unwrap();
        let pkt = build_udp_xy(tag, 0x01, 12, -5);
        assert_eq!(&pkt[..8], &[0x01, 0x23, 0x45, 0x67, 0x89, 0xab, 0xcd, 0xef]);
        assert_eq!(pkt[8], 0x01);
        assert_eq!(i16::from_be_bytes([pkt[9], pkt[10]]), 12);
        assert_eq!(i16::from_be_bytes([pkt[11], pkt[12]]), -5);

        let click = build_udp_button(tag, 0x03, 1);
        assert_eq!(click.len(), 10);
        assert_eq!(click[8], 0x03);
        assert_eq!(click[9], 1);
    }
}
