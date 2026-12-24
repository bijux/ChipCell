//! DNS responses for the source experiment's `chipcell.test` laboratory name.
//!
//! Adapted from the GPL-3.0-or-later ChipCell `main/local_dns.h`.

const HEADER_LEN: usize = 12;
const LOCAL_NAME: &[u8] = b"\x08chipcell\x04test\0";
const IPV4_ANSWER: [u8; 16] = [0xc0, 12, 0, 1, 0, 1, 0, 0, 0, 30, 0, 4, 172, 16, 0, 1];

/// Replaces a single uncompressed IN query with a local response.
///
/// Returns the response length, or `None` for an unsupported or malformed
/// query or insufficient capacity. On `None`, `buffer` is unchanged. Additional
/// records are excluded from the returned response. This is a fixed laboratory
/// responder, not a general DNS implementation.
pub fn respond(buffer: &mut [u8], length: usize) -> Option<usize> {
    if length < 17
        || length > buffer.len()
        || buffer[2] & 0xfa != 0
        || buffer[4..10] != [0, 1, 0, 0, 0, 0]
    {
        return None;
    }

    let mut at = HEADER_LEN;
    while at < length && buffer[at] != 0 {
        let label_length = usize::from(buffer[at]);
        at += 1;
        if label_length > 63 || label_length > length - at {
            return None;
        }
        at += label_length;
    }
    if at >= HEADER_LEN + 255 || at.checked_add(5)? > length || buffer[at + 3..at + 5] != [0, 1] {
        return None;
    }
    let name = &buffer[HEADER_LEN..=at];
    let local = name.len() == LOCAL_NAME.len()
        && name
            .iter()
            .zip(LOCAL_NAME)
            .all(|(a, b)| a.eq_ignore_ascii_case(b));
    let ipv4 = buffer[at + 1..at + 3] == [0, 1];
    let question_end = at + 5;
    let answer_len = if local && ipv4 { IPV4_ANSWER.len() } else { 0 };
    let response_end = question_end.checked_add(answer_len)?;
    if response_end > buffer.len() {
        return None;
    }

    buffer[2] = 0x80 | (buffer[2] & 1) | if local { 4 } else { 0 };
    buffer[3] = if local { 0 } else { 5 };
    buffer[10] = 0;
    buffer[11] = 0;
    if answer_len != 0 {
        buffer[7] = 1;
        buffer[question_end..response_end].copy_from_slice(&IPV4_ANSWER);
    }
    Some(response_end)
}
