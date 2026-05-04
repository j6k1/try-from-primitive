pub mod error;
use num_traits::FromPrimitive;

pub trait TryFromPrimitive: Sized {
    fn try_from_i8(i:i8) -> Result<Self,error::FromPrimitiveError>;
    fn try_from_u8(i:u8) -> Result<Self,error::FromPrimitiveError>;
    fn try_from_i16(i:i16) -> Result<Self,error::FromPrimitiveError>;
    fn try_from_u16(i:u16) -> Result<Self,error::FromPrimitiveError>;
    fn try_from_i32(i:i32) -> Result<Self,error::FromPrimitiveError>;
    fn try_from_u32(i:u32) -> Result<Self,error::FromPrimitiveError>;
    fn try_from_i64(i:i64) -> Result<Self,error::FromPrimitiveError>;
    fn try_from_u64(i:u64) -> Result<Self,error::FromPrimitiveError>;
    fn try_from_i128(i:i128) -> Result<Self,error::FromPrimitiveError>;
    fn try_from_u128(i:u128) -> Result<Self,error::FromPrimitiveError>;
    fn try_from_isize(i:isize) -> Result<Self,error::FromPrimitiveError>;
    fn try_from_usize(i:usize) -> Result<Self,error::FromPrimitiveError>;
    fn try_from_f32(i:f32) -> Result<Self,error::FromPrimitiveError>;
    fn try_from_f64(i:f64) -> Result<Self,error::FromPrimitiveError>;
}

impl<T> TryFromPrimitive for T where T: FromPrimitive {
    fn try_from_i8(i:i8) -> Result<Self,error::FromPrimitiveError> {
        T::from_i8(i).ok_or(error::FromPrimitiveError::new(
            format!("An error occurred during type conversion from value {} of type i8.",i)
        ))
    }

    fn try_from_u8(i:u8) -> Result<Self,error::FromPrimitiveError> {
        T::from_u8(i).ok_or(error::FromPrimitiveError::new(
            format!("An error occurred during type conversion from value {} of type u8.",i)
        ))
    }

    fn try_from_i16(i:i16) -> Result<Self,error::FromPrimitiveError> {
        T::from_i16(i).ok_or(error::FromPrimitiveError::new(
            format!("An error occurred during type conversion from value {} of type i16.",i)
        ))
    }

    fn try_from_u16(i:u16) -> Result<Self,error::FromPrimitiveError> {
        T::from_u16(i).ok_or(error::FromPrimitiveError::new(
            format!("An error occurred during type conversion from value {} of type u16.",i)
        ))
    }

    fn try_from_i32(i:i32) -> Result<Self,error::FromPrimitiveError> {
        T::from_i32(i).ok_or(error::FromPrimitiveError::new(
            format!("An error occurred during type conversion from value {} of type i32.",i)
        ))
    }

    fn try_from_u32(i:u32) -> Result<Self,error::FromPrimitiveError> {
        T::from_u32(i).ok_or(error::FromPrimitiveError::new(
            format!("An error occurred during type conversion from value {} of type u32.",i)
        ))
    }

    fn try_from_i64(i:i64) -> Result<Self,error::FromPrimitiveError> {
        T::from_i64(i).ok_or(error::FromPrimitiveError::new(
            format!("An error occurred during type conversion from value {} of type i64.",i)
        ))
    }

    fn try_from_u64(i:u64) -> Result<Self,error::FromPrimitiveError> {
        T::from_u64(i).ok_or(error::FromPrimitiveError::new(
            format!("An error occurred during type conversion from value {} of type u64.",i)
        ))
    }

    fn try_from_i128(i:i128) -> Result<Self,error::FromPrimitiveError> {
        T::from_i128(i).ok_or(error::FromPrimitiveError::new(
            format!("An error occurred during type conversion from value {} of type i128.",i)
        ))
    }

    fn try_from_u128(i:u128) -> Result<Self,error::FromPrimitiveError> {
        T::from_u128(i).ok_or(error::FromPrimitiveError::new(
            format!("An error occurred during type conversion from value {} of type u128.",i)
        ))
    }

    fn try_from_isize(i:isize) -> Result<Self,error::FromPrimitiveError> {
        T::from_isize(i).ok_or(error::FromPrimitiveError::new(
            format!("An error occurred during type conversion from value {} of type isize.",i)
        ))
    }

    fn try_from_usize(i:usize) -> Result<Self,error::FromPrimitiveError> {
        T::from_usize(i).ok_or(error::FromPrimitiveError::new(
            format!("An error occurred during type conversion from value {} of type usize.",i)
        ))
    }

    fn try_from_f32(i:f32) -> Result<Self,error::FromPrimitiveError> {
        T::from_f32(i).ok_or(error::FromPrimitiveError::new(
            format!("An error occurred during type conversion from value {} of type f32.",i)
        ))
    }

    fn try_from_f64(i:f64) -> Result<Self,error::FromPrimitiveError> {
        T::from_f64(i).ok_or(error::FromPrimitiveError::new(
            format!("An error occurred during type conversion from value {} of type f64.",i)
        ))
    }
}