use crate::digit_table::*;
use core::ptr;

#[cfg_attr(feature = "no-panic", inline)]
pub unsafe fn write_exponent3(mut k: isize, mut result: *mut u8) -> usize {
    let sign = k < 0;
    if sign {
        *result = b'-';
        result = result.offset(1);
        k = -k;
    }

    debug_assert!(k < 1000);
    if k >= 100 {
        *result = b'0' + (k / 100) as u8;
        k %= 100;
        let d = DIGIT_TABLE.as_ptr().offset(k * 2);
        ptr::copy_nonoverlapping(d, result.offset(1), 2);
        sign as usize + 3
    } else if k >= 10 {
        let d = DIGIT_TABLE.as_ptr().offset(k * 2);
        ptr::copy_nonoverlapping(d, result, 2);
        sign as usize + 2
    } else {
        *result = b'0' + k as u8;
        sign as usize + 1
    }
}

#[cfg_attr(feature = "no-panic", inline)]
pub unsafe fn write_exponent2(mut k: isize, mut result: *mut u8) -> usize {
    let sign = k < 0;
    if sign {
        *result = b'-';
        result = result.offset(1);
        k = -k;
    }

    debug_assert!(k < 100);
    if k >= 10 {
        let d = DIGIT_TABLE.as_ptr().offset(k * 2);
        ptr::copy_nonoverlapping(d, result, 2);
        sign as usize + 2
    } else {
        *result = b'0' + k as u8;
        sign as usize + 1
    }
}
#[cfg(test)]
mod tests_rug_24 {
    use super::*;
    use core::ptr;

    #[test]
    fn test_rug() {
        let mut p0: isize = 123; // Sample data for isize
        let mut buffer: [u8; 4] = [0; 4]; // Buffer to hold the result, size should be enough to hold the result including sign and digits
        let mut p1: *mut u8 = buffer.as_mut_ptr();

        unsafe {
            crate::pretty::exponent::write_exponent3(p0, p1);
        }

        assert_eq!(buffer[0], b'+'); // Since 123 is positive, the first byte should be '+'
        assert_eq!(buffer[1], b'1');
        assert_eq!(buffer[2], b'2');
        assert_eq!(buffer[3], b'3');
    }
}#[cfg(test)]
mod tests_rug_25 {
    use super::*;
    use crate::pretty::exponent::write_exponent2;
    use std::ptr;

    #[test]
    fn test_rug() {
        let mut k: isize = -15; // Example sample data for isize
        let mut buffer: [u8; 3] = [0; 3]; // Buffer to hold the result, size should be enough to handle the output
        let mut p1: *mut u8 = buffer.as_mut_ptr(); // Pointer to the mutable buffer

        unsafe {
            let result_len = write_exponent2(k, p1);
            assert_eq!(result_len, 3); // "-15" has 3 characters
            assert_eq!(*p1.offset(0), b'-');
            assert_eq!(*p1.offset(1), b'1');
            assert_eq!(*p1.offset(2), b'5');
        }
    }

    #[test]
    fn test_rug_positive() {
        let mut k: isize = 42; // Example sample data for isize
        let mut buffer: [u8; 3] = [0; 3]; // Buffer to hold the result, size should be enough to handle the output
        let mut p1: *mut u8 = buffer.as_mut_ptr(); // Pointer to the mutable buffer

        unsafe {
            let result_len = write_exponent2(k, p1);
            assert_eq!(result_len, 2); // "42" has 2 characters
            assert_eq!(*p1.offset(0), b'4');
            assert_eq!(*p1.offset(1), b'2');
        }
    }

    #[test]
    fn test_rug_single_digit() {
        let mut k: isize = 7; // Example sample data for isize
        let mut buffer: [u8; 2] = [0; 2]; // Buffer to hold the result, size should be enough to handle the output
        let mut p1: *mut u8 = buffer.as_mut_ptr(); // Pointer to the mutable buffer

        unsafe {
            let result_len = write_exponent2(k, p1);
            assert_eq!(result_len, 1); // "7" has 1 character
            assert_eq!(*p1.offset(0), b'7');
        }
    }

    #[test]
    fn test_rug_zero() {
        let mut k: isize = 0; // Example sample data for isize
        let mut buffer: [u8; 2] = [0; 2]; // Buffer to hold the result, size should be enough to handle the output
        let mut p1: *mut u8 = buffer.as_mut_ptr(); // Pointer to the mutable buffer

        unsafe {
            let result_len = write_exponent2(k, p1);
            assert_eq!(result_len, 1); // "0" has 1 character
            assert_eq!(*p1.offset(0), b'0');
        }
    }
}