const INCLUDED: &str = file!();

fn located() -> &'static std::panic::Location<'static> {
    paths::location(INCLUDED)
}
