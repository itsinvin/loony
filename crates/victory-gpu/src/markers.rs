//! Marker events on the card's timeline, for Microsoft PIX and NVIDIA Nsight
//! Graphics.
//!
//! The layer's own timeline ([`crate::timeline`], the Chrome trace) records what
//! the *CPU* was doing and when each submission began and ended on the card.
//! That answers a different question from "what does a capture show", and a
//! capture is exactly what you open when a frame is late for a reason the frame
//! line does not name: PIX shows the gaps between submissions, Nsight shows what
//! a shader and a draw actually cost, and both read marker events. Without them
//! a capture of this layer is an undifferentiated run of work named after
//! shaders.
//!
//! So the layer names its own work on the card's timeline:
//!
//! - the title's frame work, marked where a host list is submitted
//!   ([`mark`]), with how many of the title's calls it carries;
//! - the layer's own work, marked as *ranges* over the lists it records itself
//!   ([`Zone`]): copies, uploads, in-place conversions.
//!
//! One mechanism serves both tools, because both read the standard D3D12 marker
//! events, and neither has to be installed for the layer to build. Names travel
//! with the event, so a capture taken later still reads well.
//!
//! `VICTORY_MARKS=1` turns the markers on; without it a call is one load of a
//! flag and nothing is written. That keeps the measured frame as it is: a marker
//! costs a little of the recording thread's time and a little command buffer,
//! and this is a layer whose frame is measured.

use std::sync::OnceLock;

use windows::Win32::Graphics::Direct3D12::ID3D12GraphicsCommandList;

/// Whether the markers are wanted.
pub(crate) fn asked() -> bool {
    static ASKED: OnceLock<bool> = OnceLock::new();
    *ASKED.get_or_init(|| std::env::var_os("VICTORY_MARKS").is_some_and(|v| v != "0"))
}

/// The name as a capture tool reads it: UTF-16, zero-terminated.
fn wide(name: &str) -> Vec<u16> {
    name.encode_utf16().chain(std::iter::once(0u16)).collect()
}

/// A named, instant point on the card's timeline.
pub(crate) fn mark(list: &ID3D12GraphicsCommandList, name: &str) {
    if !asked() {
        return;
    }
    let text = wide(name);
    let bytes = (text.len() * std::mem::size_of::<u16>()) as u32;
    // SAFETY: the list is recording; `text` outlives the call.
    unsafe { list.SetMarker(0, Some(text.as_ptr().cast()), bytes) };
}

/// A named range, from here until [`end`] or the drop of a [`Zone`].
pub(crate) fn begin(list: &ID3D12GraphicsCommandList, name: &str) {
    if !asked() {
        return;
    }
    let text = wide(name);
    let bytes = (text.len() * std::mem::size_of::<u16>()) as u32;
    // SAFETY: the list is recording; `text` outlives the call.
    unsafe { list.BeginEvent(0, Some(text.as_ptr().cast()), bytes) };
}

/// Ends a range opened with [`begin`].
pub(crate) fn end(list: &ID3D12GraphicsCommandList) {
    if !asked() {
        return;
    }
    // SAFETY: the list is recording.
    unsafe { list.EndEvent() };
}

/// A named range on a list, open until it is dropped.
pub(crate) struct Zone<'a> {
    list: &'a ID3D12GraphicsCommandList,
}

impl<'a> Zone<'a> {
    pub(crate) fn new(list: &'a ID3D12GraphicsCommandList, name: &str) -> Self {
        begin(list, name);
        Zone { list }
    }
}

impl Drop for Zone<'_> {
    fn drop(&mut self) {
        end(self.list);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_markers_are_off_until_asked_for() {
        // Tests run without VICTORY_MARKS. The default frame must not pay for
        // markers nobody asked to see.
        assert!(!asked());
    }

    #[test]
    fn names_read_as_text_in_a_capture() {
        // What both tools expect: UTF-16 text, zero-terminated, whole wchar_ts.
        let text = wide("the title's work");
        assert_eq!(text.len(), 17); // sixteen characters and the terminator
        assert_eq!(text.last().copied(), Some(0u16));
        assert_eq!(
            &text[..16],
            "the title's work".encode_utf16().collect::<Vec<_>>()
        );
        assert_eq!(text.len() * std::mem::size_of::<u16>() % 2, 0);
        // A short name is still a whole word: no truncation in the middle of one.
        assert_eq!(wide("ok").len(), 3);
        assert_eq!(wide("").len(), 1); // the terminator on its own
    }
}
