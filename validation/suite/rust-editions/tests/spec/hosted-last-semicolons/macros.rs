#[macro_export]
macro_rules! statement {
    ($value:expr) => {
        $value;
    };
}

#[macro_export]
macro_rules! through {
    ($($token:tt)*) => { $($token)* };
}

#[macro_export]
macro_rules! declare {
    ($name:ident) => {
        macro_rules! $name {
            () => {
                4;
            };
        }
    };
}
