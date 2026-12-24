use crate::common::stream_buffer_encoder::lzma_stream_buffer_encode;
use crate::types::*;
use core::mem::MaybeUninit;
/// `out_pos` advances past the encoded bytes on success and stays where it was
/// otherwise.
///
/// # Safety
/// `allocator` must be NULL or valid for the whole call.
pub unsafe fn lzma_easy_buffer_encode(
    preset: u32,
    check: lzma_check,
    allocator: *const lzma_allocator,
    input: &[u8],
    out: &mut [MaybeUninit<u8>],
    out_pos: &mut size_t,
) -> lzma_ret {
    // See lzma_easy_encoder for why this is zeroed.
    let mut opt_easy = MaybeUninit::<lzma_options_easy>::zeroed().assume_init();
    if lzma_easy_preset(&mut opt_easy, preset) {
        return LZMA_OPTIONS_ERROR;
    }
    lzma_stream_buffer_encode(&opt_easy.filters, check, allocator, input, out, out_pos)
}
