fn sequential_pack<F, R>(f: F) -> R
where
    F: ::core::ops::FnOnce(&::std::thread::Scope<'_, '_>) -> R,
{
    ::std::thread::scope(f)
}
