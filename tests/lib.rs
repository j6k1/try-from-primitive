use try_from_primitive::TryFromPrimitive;

macro_rules! assert_try_from_primitive {
    ($target:ty, $method:ident, $ok:expr, $expected:expr, $err:expr, $ty:literal) => {
        let ok = <$target as TryFromPrimitive>::$method($ok).unwrap();
        assert_eq!(ok, $expected);

        let err = <$target as TryFromPrimitive>::$method($err).unwrap_err();
        assert_eq!(
            err.to_string(),
            format!(
                "An error occurred during type conversion from value {} of type {}.",
                $err, $ty
            )
        );
    };
}

macro_rules! assert_try_from_primitive_ok {
    ($target:ty, $method:ident, $ok:expr, $expected:expr) => {
        let ok = <$target as TryFromPrimitive>::$method($ok).unwrap();
        assert_eq!(ok, $expected);
    };
}

#[test]
fn try_from_i8_returns_ok_value_or_error_message() {
    assert_try_from_primitive!(u8, try_from_i8, 1, 1, -1, "i8");
}

#[test]
fn try_from_u8_returns_ok_value_or_error_message() {
    assert_try_from_primitive!(i8, try_from_u8, 1, 1, 128, "u8");
}

#[test]
fn try_from_i16_returns_ok_value_or_error_message() {
    assert_try_from_primitive!(i8, try_from_i16, 1, 1, 128, "i16");
}

#[test]
fn try_from_u16_returns_ok_value_or_error_message() {
    assert_try_from_primitive!(i8, try_from_u16, 1, 1, 128, "u16");
}

#[test]
fn try_from_i32_returns_ok_value_or_error_message() {
    assert_try_from_primitive!(i8, try_from_i32, 1, 1, 128, "i32");
}

#[test]
fn try_from_u32_returns_ok_value_or_error_message() {
    assert_try_from_primitive!(i8, try_from_u32, 1, 1, 128, "u32");
}

#[test]
fn try_from_i64_returns_ok_value_or_error_message() {
    assert_try_from_primitive!(i8, try_from_i64, 1, 1, 128, "i64");
}

#[test]
fn try_from_u64_returns_ok_value_or_error_message() {
    assert_try_from_primitive!(i8, try_from_u64, 1, 1, 128, "u64");
}

#[test]
fn try_from_i128_returns_ok_value_or_error_message() {
    assert_try_from_primitive!(i8, try_from_i128, 1, 1, 128, "i128");
}

#[test]
fn try_from_u128_returns_ok_value_or_error_message() {
    assert_try_from_primitive!(i8, try_from_u128, 1, 1, 128, "u128");
}

#[test]
fn try_from_isize_returns_ok_value_or_error_message() {
    assert_try_from_primitive!(i8, try_from_isize, 1, 1, 128, "isize");
}

#[test]
fn try_from_usize_returns_ok_value_or_error_message() {
    assert_try_from_primitive!(i8, try_from_usize, 1, 1, 128, "usize");
}

#[test]
fn try_from_f32_returns_ok_value_or_error_message() {
    assert_try_from_primitive!(i8, try_from_f32, 1.0, 1, 128.0, "f32");
}

#[test]
fn try_from_f64_returns_ok_value_or_error_message() {
    assert_try_from_primitive!(i8, try_from_f64, 1.0, 1, 128.0, "f64");
}

#[test]
fn conversion_to_u8_returns_ok_value_or_error_message() {
    assert_try_from_primitive!(u8, try_from_i16, 255, 255, 256, "i16");
}

#[test]
fn conversion_to_i16_returns_ok_value_or_error_message() {
    assert_try_from_primitive!(i16, try_from_i32, 32767, 32767, 32768, "i32");
}

#[test]
fn conversion_to_u16_returns_ok_value_or_error_message() {
    assert_try_from_primitive!(u16, try_from_i32, 65535, 65535, -1, "i32");
}

#[test]
fn conversion_to_i32_returns_ok_value_or_error_message() {
    assert_try_from_primitive!(
        i32,
        try_from_i64,
        i32::MAX as i64,
        i32::MAX,
        i32::MAX as i64 + 1,
        "i64"
    );
}

#[test]
fn conversion_to_u32_returns_ok_value_or_error_message() {
    assert_try_from_primitive!(u32, try_from_i64, u32::MAX as i64, u32::MAX, -1, "i64");
}

#[test]
fn conversion_to_i64_returns_ok_value_or_error_message() {
    assert_try_from_primitive!(
        i64,
        try_from_i128,
        i64::MAX as i128,
        i64::MAX,
        i64::MAX as i128 + 1,
        "i128"
    );
}

#[test]
fn conversion_to_u64_returns_ok_value_or_error_message() {
    assert_try_from_primitive!(
        u64,
        try_from_u128,
        u64::MAX as u128,
        u64::MAX,
        u64::MAX as u128 + 1,
        "u128"
    );
}

#[test]
fn conversion_to_i128_returns_ok_value_or_error_message() {
    assert_try_from_primitive!(
        i128,
        try_from_u128,
        i128::MAX as u128,
        i128::MAX,
        i128::MAX as u128 + 1,
        "u128"
    );
}

#[test]
fn conversion_to_u128_returns_ok_value_or_error_message() {
    assert_try_from_primitive!(u128, try_from_i128, i128::MAX, i128::MAX as u128, -1, "i128");
}

#[test]
fn conversion_to_f32_returns_ok_value() {
    assert_try_from_primitive_ok!(f32, try_from_f64, 1.5, 1.5);
}

#[test]
fn conversion_to_f64_returns_ok_value() {
    assert_try_from_primitive_ok!(f64, try_from_u128, u128::MAX, u128::MAX as f64);
}

#[test]
fn conversion_to_isize_returns_ok_value_or_error_message() {
    assert_try_from_primitive!(
        isize,
        try_from_i128,
        isize::MAX as i128,
        isize::MAX,
        isize::MAX as i128 + 1,
        "i128"
    );
}

#[test]
fn conversion_to_usize_returns_ok_value_or_error_message() {
    assert_try_from_primitive!(
        usize,
        try_from_u128,
        usize::MAX as u128,
        usize::MAX,
        usize::MAX as u128 + 1,
        "u128"
    );
}
