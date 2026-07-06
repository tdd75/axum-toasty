pub fn calculate_offset(page: Option<u64>, page_size: u64) -> u64 {
    match page {
        Some(p) if p > 0 => (p - 1) * page_size,
        _ => 0,
    }
}

pub fn clamp_page_size(page_size: Option<u64>, page_size_limit: Option<u64>) -> Option<u64> {
    match (page_size, page_size_limit) {
        (Some(page_size), Some(limit)) => Some(page_size.min(limit)),
        (page_size, _) => page_size,
    }
}
