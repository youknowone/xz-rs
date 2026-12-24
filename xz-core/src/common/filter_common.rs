use crate::types::*;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct filter_features {
    pub id: lzma_vli,
    pub options_size: size_t,
    pub non_last_ok: bool,
    pub last_ok: bool,
    pub changes_size: bool,
}
static FEATURES: [filter_features; 12] = [
    filter_features {
        id: LZMA_FILTER_LZMA1,
        options_size: core::mem::size_of::<lzma_options_lzma>(),
        non_last_ok: false,
        last_ok: true,
        changes_size: true,
    },
    filter_features {
        id: LZMA_FILTER_LZMA1EXT,
        options_size: core::mem::size_of::<lzma_options_lzma>(),
        non_last_ok: false,
        last_ok: true,
        changes_size: true,
    },
    filter_features {
        id: LZMA_FILTER_LZMA2,
        options_size: core::mem::size_of::<lzma_options_lzma>(),
        non_last_ok: false,
        last_ok: true,
        changes_size: true,
    },
    filter_features {
        id: LZMA_FILTER_X86,
        options_size: core::mem::size_of::<lzma_options_bcj>(),
        non_last_ok: true,
        last_ok: false,
        changes_size: false,
    },
    filter_features {
        id: LZMA_FILTER_POWERPC,
        options_size: core::mem::size_of::<lzma_options_bcj>(),
        non_last_ok: true,
        last_ok: false,
        changes_size: false,
    },
    filter_features {
        id: LZMA_FILTER_IA64,
        options_size: core::mem::size_of::<lzma_options_bcj>(),
        non_last_ok: true,
        last_ok: false,
        changes_size: false,
    },
    filter_features {
        id: LZMA_FILTER_ARM,
        options_size: core::mem::size_of::<lzma_options_bcj>(),
        non_last_ok: true,
        last_ok: false,
        changes_size: false,
    },
    filter_features {
        id: LZMA_FILTER_ARMTHUMB,
        options_size: core::mem::size_of::<lzma_options_bcj>(),
        non_last_ok: true,
        last_ok: false,
        changes_size: false,
    },
    filter_features {
        id: LZMA_FILTER_ARM64,
        options_size: core::mem::size_of::<lzma_options_bcj>(),
        non_last_ok: true,
        last_ok: false,
        changes_size: false,
    },
    filter_features {
        id: LZMA_FILTER_SPARC,
        options_size: core::mem::size_of::<lzma_options_bcj>(),
        non_last_ok: true,
        last_ok: false,
        changes_size: false,
    },
    filter_features {
        id: LZMA_FILTER_RISCV,
        options_size: core::mem::size_of::<lzma_options_bcj>(),
        non_last_ok: true,
        last_ok: false,
        changes_size: false,
    },
    filter_features {
        id: LZMA_FILTER_DELTA,
        options_size: core::mem::size_of::<lzma_options_delta>(),
        non_last_ok: true,
        last_ok: false,
        changes_size: false,
    },
];

fn filter_features_find(id: lzma_vli) -> Option<&'static filter_features> {
    FEATURES.iter().find(|features| features.id == id)
}

fn filter_options_size(id: lzma_vli) -> Option<size_t> {
    filter_features_find(id).map(|features| features.options_size)
}

pub(crate) unsafe fn lzma_filter_options_free(
    filter: lzma_filter,
    allocator: *const lzma_allocator,
) {
    if filter.options.is_null() {
        return;
    }
    if let Some(size) = filter_options_size(filter.id) {
        crate::alloc::internal_free_bytes(filter.options, size, allocator);
    } else {
        debug_assert!(false, "unknown filter options size");
        #[cfg(feature = "custom_allocator")]
        lzma_free(filter.options, allocator);
    }
}

/// The filters of a chain without what follows them. C ends a filter array with
/// an entry whose `id` is `LZMA_VLI_UNKNOWN`; a slice may end the same way, or
/// hold the filters and nothing else. Every function that takes a chain accepts
/// both, and `lzma_filter::options` keeps C's contract: NULL, or the options
/// struct that `id` names.
pub fn lzma_filter_chain(filters: &[lzma_filter]) -> &[lzma_filter] {
    let end = filters.iter().position(|f| f.id == LZMA_VLI_UNKNOWN);
    &filters[..end.unwrap_or(filters.len())]
}

/// Copies the chain and the options it points at into `real_dest`, which is
/// left as it was when an error is returned.
///
/// # Safety
/// Every `options` in `src` is copied as the options struct its `id` names. On
/// success those in `real_dest` own allocations from `allocator`; the ones that
/// were there before are not freed.
pub unsafe fn lzma_filters_copy(
    src: &[lzma_filter],
    real_dest: &mut [lzma_filter; FILTER_ARRAY_SIZE],
    allocator: *const lzma_allocator,
) -> lzma_ret {
    let mut dest = NO_FILTERS;
    let mut ret: lzma_ret = LZMA_OK;
    let mut i: usize = 0;
    for filter in lzma_filter_chain(src) {
        if i == LZMA_FILTERS_MAX as usize {
            ret = LZMA_OPTIONS_ERROR;
            break;
        }
        if !filter.options.is_null() {
            let Some(size) = filter_options_size(filter.id) else {
                ret = LZMA_OPTIONS_ERROR;
                break;
            };
            let options = crate::alloc::internal_alloc_bytes(size, allocator);
            if options.is_null() {
                ret = LZMA_MEM_ERROR;
                break;
            }
            core::ptr::copy_nonoverlapping(filter.options as *const u8, options as *mut u8, size);
            dest[i].options = options;
        }
        dest[i].id = filter.id;
        i += 1;
    }
    if ret != LZMA_OK {
        while i > 0 {
            i -= 1;
            lzma_filter_options_free(dest[i], allocator);
        }
        return ret;
    }
    *real_dest = dest;
    LZMA_OK
}
/// Frees the options of the chain and leaves an empty one behind.
///
/// # Safety
/// Every `options` in the chain must own an allocation from `allocator`.
pub unsafe fn lzma_filters_free(filters: &mut [lzma_filter], allocator: *const lzma_allocator) {
    for filter in filters.iter_mut().take(LZMA_FILTERS_MAX as usize) {
        if filter.id == LZMA_VLI_UNKNOWN {
            break;
        }
        lzma_filter_options_free(*filter, allocator);
        filter.options = core::ptr::null_mut();
        filter.id = LZMA_VLI_UNKNOWN;
    }
}
/// Answers the filters of a chain that liblzma can run, or the error C gives.
pub fn lzma_validate_chain(filters: &[lzma_filter]) -> Result<&[lzma_filter], lzma_ret> {
    let mut count: usize = 0;
    let mut changes_size_count: size_t = 0;
    let mut non_last_ok: bool = true;
    let mut last_ok: bool = false;
    for filter in filters {
        if filter.id == LZMA_VLI_UNKNOWN {
            break;
        }
        let Some(features) = filter_features_find(filter.id) else {
            return Err(LZMA_OPTIONS_ERROR);
        };
        if !non_last_ok {
            return Err(LZMA_OPTIONS_ERROR);
        }
        non_last_ok = features.non_last_ok;
        last_ok = features.last_ok;
        changes_size_count += features.changes_size as size_t;
        count += 1;
    }
    if count == 0 {
        return Err(LZMA_PROG_ERROR);
    }
    if count > LZMA_FILTERS_MAX as usize || !last_ok || changes_size_count > 3 {
        return Err(LZMA_OPTIONS_ERROR);
    }
    Ok(&filters[..count])
}
pub unsafe fn lzma_raw_coder_init(
    next: *mut lzma_next_coder,
    allocator: *const lzma_allocator,
    options: &[lzma_filter],
    coder_find: unsafe fn(lzma_vli) -> *const lzma_filter_coder,
    is_encoder: bool,
) -> lzma_ret {
    let options = match lzma_validate_chain(options) {
        Ok(options) => options,
        Err(ret) => return ret,
    };
    let count = options.len();
    let mut filters: [lzma_filter_info; LZMA_FILTERS_MAX as usize] = [lzma_filter_info_s {
        id: LZMA_VLI_UNKNOWN,
        init: None,
        options: core::ptr::null_mut(),
    };
        LZMA_FILTERS_MAX as usize];
    for (i, filter) in options.iter().enumerate() {
        let fc: *const lzma_filter_coder = coder_find(filter.id);
        if fc.is_null() || (*fc).init.is_none() {
            return LZMA_OPTIONS_ERROR;
        }
        // The encoder starts with the last filter, which writes the output.
        let j = if is_encoder { count - i - 1 } else { i };
        filters[j] = lzma_filter_info_s {
            id: filter.id,
            init: (*fc).init,
            options: filter.options,
        };
    }
    let ret: lzma_ret = lzma_next_filter_init(next, allocator, &filters[..count]);
    if ret != LZMA_OK {
        lzma_next_end(next, allocator);
    }
    ret
}
pub unsafe fn lzma_raw_coder_memusage(
    coder_find: unsafe fn(lzma_vli) -> *const lzma_filter_coder,
    filters: &[lzma_filter],
) -> u64 {
    let Ok(filters) = lzma_validate_chain(filters) else {
        return UINT64_MAX;
    };
    let mut total: u64 = 0;
    for filter in filters {
        let fc: *const lzma_filter_coder = coder_find(filter.id);
        if fc.is_null() {
            return UINT64_MAX;
        }
        if let Some(memusage) = (*fc).memusage {
            let usage: u64 = memusage(filter.options) as u64;
            if usage == UINT64_MAX {
                return UINT64_MAX;
            }
            total += usage;
        } else {
            total += 1024;
        }
    }
    total + LZMA_MEMUSAGE_BASE
}
