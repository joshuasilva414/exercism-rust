use std::cmp::PartialEq;
use std::fmt;

#[derive(PartialEq)]
pub struct Clock(i32);

impl Clock {
    pub fn new(hours: i32, minutes: i32) -> Self {
        return Self(Self::normalize((hours * 60 + minutes) % 1440));
    }

    pub fn add_minutes(&self, minutes: i32) -> Self {
        return Self(Self::normalize(self.0 + minutes));
    }

    fn normalize(m: i32) -> i32 {
        let mut minutes = m % 1440;
        if minutes < 0 {
            minutes += 1440;
        }
        return minutes;
    }
}

impl fmt::Display for Clock {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:0>2}:{:0>2}", self.0 / 60, self.0 % 60)
    }
}

impl fmt::Debug for Clock {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:0>2}:{:0>2}", self.0 / 60, self.0 % 60)
    }
}