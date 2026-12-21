pub trait ToDigit {
    fn to_digit(&self) -> Option<u8>;
}

impl ToDigit for u8 {
    fn to_digit(&self) -> Option<u8> {
        if self.is_ascii_digit() {
            return Some(*self - b'0');
        }
        None
    }
}

pub trait ParseableUpperId: Iterator {
    fn next_ascii_uppercase_id(&mut self) -> Option<usize>;
}

impl<T: Iterator<Item = u8>> ParseableUpperId for T {
    fn next_ascii_uppercase_id(&mut self) -> Option<usize> {
        let mut id: usize = 0;
        while let Some(byte) = self.next() {
            if byte.is_ascii_uppercase() {
                id = id * 27 + (byte - (b'@')) as usize;
            } else if id != 0 {
                return Some(id);
            }
        }
        if id != 0 {
            return Some(id);
        }
        None
    }
}

pub trait ParsableNonWhitespaceByte: Iterator {
    fn next_non_whitespace_byte(&mut self) -> Option<u8>;
}

impl<T: Iterator<Item = u8>> ParsableNonWhitespaceByte for T {
    fn next_non_whitespace_byte(&mut self) -> Option<u8> {
        for byte in self {
            if byte.is_ascii_whitespace() {
                continue;
            }

            return Some(byte);
        }
        None
    }
}

pub trait ParsableDigit: Iterator {
    fn next_digit(&mut self) -> Option<u8>;
}

impl<T: Iterator<Item = u8>> ParsableDigit for T {
    fn next_digit(&mut self) -> Option<u8> {
        self.next().and_then(|n| n.to_digit())
    }
}

pub trait Parsable<T>: Iterator {
    fn next_number(&mut self) -> Option<T>;
}

pub trait ParsableWith<T>: Iterator {
    fn next_number_with(&mut self, start: u8) -> Option<T>;
}

pub trait ParsableStrict<T>: Iterator {
    fn next_number_strict(&mut self) -> (Option<T>, Option<u8>);
}

macro_rules! parsable_number {
    ($type:ident) => {
        impl<T: Iterator<Item = u8>> Parsable<$type> for T {
            fn next_number(&mut self) -> Option<$type> {
                let mut value: Option<$type> = None;
                for byte in self {
                    if let Some(digit) = byte.to_digit() {
                        if let Some(current) = value {
                            value = Some(current * 10 + digit as $type);
                        } else {
                            value = Some(digit as $type);
                        }
                    } else if value.is_some() {
                        return value;
                    }
                }

                value
            }
        }
    };
}

macro_rules! parsable_number_with {
    ($type:ident) => {
        impl<T: Iterator<Item = u8>> ParsableWith<$type> for T {
            fn next_number_with(&mut self, start: u8) -> Option<$type> {
                let mut value: Option<$type> = None;

                if let Some(digit) = start.to_digit() {
                    value = Some(digit as $type);
                }

                for byte in self {
                    if let Some(digit) = byte.to_digit() {
                        if let Some(current) = value {
                            value = Some(current * 10 + digit as $type);
                        } else {
                            value = Some(digit as $type);
                        }
                    } else if value.is_some() {
                        return value;
                    }
                }

                value
            }
        }
    };
}

macro_rules! parsable_number_strict {
    ($type:ident) => {
        impl<T: Iterator<Item = u8>> ParsableStrict<$type> for T {
            fn next_number_strict(&mut self) -> (Option<$type>, Option<u8>) {
                let mut value: Option<$type> = None;
                for byte in self {
                    if let Some(digit) = byte.to_digit() {
                        if let Some(current) = value {
                            value = Some(current * 10 + digit as $type);
                        } else {
                            value = Some(digit as $type);
                        }
                    } else {
                        return (value, Some(byte));
                    }
                }

                (value, None)
            }
        }
    };
}

macro_rules! parsable_negative_number {
    ($type:ident) => {
        impl<T: Iterator<Item = u8>> Parsable<$type> for T {
            fn next_number(&mut self) -> Option<$type> {
                let mut negative = false;
                let mut value: Option<$type> = None;
                for byte in self {
                    if let Some(digit) = byte.to_digit() {
                        if let Some(current) = value {
                            value = Some(current * 10 + digit as $type);
                        } else {
                            value = Some(digit as $type);
                        }
                    } else if let Some(value) = value {
                        if negative {
                            return Some(-value);
                        }
                        return Some(value);
                    } else if byte == b'-' {
                        negative = true;
                    } else {
                        negative = false;
                    }
                }

                if let Some(value) = value {
                    if negative {
                        return Some(-value);
                    }
                    return Some(value);
                }
                None
            }
        }
    };
}

macro_rules! parsable_negative_number_with {
    ($type:ident) => {
        impl<T: Iterator<Item = u8>> ParsableWith<$type> for T {
            fn next_number_with(&mut self, start: u8) -> Option<$type> {
                let mut value: Option<$type> = None;
                let mut negative = false;

                if let Some(digit) = start.to_digit() {
                    value = Some(digit as $type);
                } else if start == b'-' {
                    negative = true;
                }

                for byte in self {
                    if let Some(digit) = byte.to_digit() {
                        if let Some(current) = value {
                            value = Some(current * 10 + digit as $type);
                        } else {
                            value = Some(digit as $type);
                        }
                    } else if let Some(value) = value {
                        if negative {
                            return Some(-value);
                        }
                        return Some(value);
                    }
                }

                if let Some(value) = value {
                    if negative {
                        return Some(-value);
                    }
                    return Some(value);
                }
                None
            }
        }
    };
}

macro_rules! parsable_negative_number_strict {
    ($type:ident) => {
        impl<T: Iterator<Item = u8>> ParsableStrict<$type> for T {
            fn next_number_strict(&mut self) -> (Option<$type>, Option<u8>) {
                let mut negative = false;
                let mut value: Option<$type> = None;
                for byte in self {
                    if let Some(digit) = byte.to_digit() {
                        if let Some(current) = value {
                            value = Some(current * 10 + digit as $type);
                        } else {
                            value = Some(digit as $type);
                        }
                    } else if byte == b'-' {
                        negative = true;
                    } else if let Some(value) = value {
                        if negative {
                            return (Some(-value), Some(byte));
                        }
                        return (Some(value), Some(byte));
                    } else {
                        return (None, Some(byte));
                    }
                }

                if let Some(value) = value {
                    if negative {
                        return (Some(-value), None);
                    }
                    return (Some(value), None);
                }
                (None, None)
            }
        }
    };
}

macro_rules! parsable_float_number {
    ($type:ident) => {
        impl<T: Iterator<Item = u8>> Parsable<$type> for T {
            fn next_number(&mut self) -> Option<$type> {
                let mut negative = false;
                let mut value: Option<$type> = None;
                for byte in self {
                    if let Some(digit) = byte.to_digit() {
                        if let Some(current) = value {
                            value = Some(current * 10.0 + digit as $type);
                        } else {
                            value = Some(digit as $type);
                        }
                    } else if let Some(value) = value {
                        if negative {
                            return Some(-value);
                        }
                        return Some(value);
                    } else if byte == b'-' && value.is_none() {
                        negative = true;
                    } else {
                        negative = false;
                    }
                }

                if let Some(value) = value {
                    if negative {
                        return Some(-value);
                    }
                    return Some(value);
                }
                None
            }
        }
    };
}

macro_rules! parsable_float_number_strict {
    ($type:ident) => {
        impl<T: Iterator<Item = u8>> ParsableStrict<$type> for T {
            fn next_number_strict(&mut self) -> (Option<$type>, Option<u8>) {
                let mut negative = false;
                let mut value: Option<$type> = None;
                for byte in self {
                    if let Some(digit) = byte.to_digit() {
                        if let Some(current) = value {
                            value = Some(current * 10.0 + digit as $type);
                        } else {
                            value = Some(digit as $type);
                        }
                    } else if byte == b'-' && value.is_none() {
                        negative = true;
                    } else if let Some(value) = value {
                        if negative {
                            return (Some(-value), Some(byte));
                        }
                        return (Some(value), Some(byte));
                    } else {
                        return (None, Some(byte));
                    }
                }

                if let Some(value) = value {
                    if negative {
                        return (Some(-value), None);
                    }
                    return (Some(value), None);
                }
                (None, None)
            }
        }
    };
}

parsable_number!(u8);
parsable_number!(u16);
parsable_number!(u32);
parsable_number!(u64);
parsable_number!(u128);
parsable_number!(usize);
parsable_number_with!(u8);
parsable_number_with!(u16);
parsable_number_with!(u32);
parsable_number_with!(u64);
parsable_number_with!(u128);
parsable_number_with!(usize);
parsable_number_strict!(u8);
parsable_number_strict!(u16);
parsable_number_strict!(u32);
parsable_number_strict!(u64);
parsable_number_strict!(u128);
parsable_number_strict!(usize);
parsable_float_number!(f32);
parsable_float_number!(f64);
parsable_float_number_strict!(f32);
parsable_float_number_strict!(f64);
parsable_negative_number!(i8);
parsable_negative_number!(i16);
parsable_negative_number!(i32);
parsable_negative_number!(i64);
parsable_negative_number!(i128);
parsable_negative_number!(isize);
parsable_negative_number_with!(i8);
parsable_negative_number_with!(i16);
parsable_negative_number_with!(i32);
parsable_negative_number_with!(i64);
parsable_negative_number_with!(i128);
parsable_negative_number_with!(isize);
parsable_negative_number_strict!(i8);
parsable_negative_number_strict!(i16);
parsable_negative_number_strict!(i32);
parsable_negative_number_strict!(i64);
parsable_negative_number_strict!(i128);
parsable_negative_number_strict!(isize);
