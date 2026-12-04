pub struct RawInputs {
    pub low: u16,
    pub mid: u16,
    pub high: u16,
}

pub struct OutputRange {
    pub low: u16,
    pub high: u16,
}

pub trait RangeMapper {
    fn map(raw_input: u16) -> u16;
    fn map_inverted(raw_input: u16) -> u16;
}

pub struct LinearRangeMapper {
    raw_inputs: RawInputs,
    target_range: OutputRange,
}

impl LinearRangeMapper {
    pub fn new(raw_inputs: RawInputs, target_range: OutputRange) -> Self {
        Self {
            raw_inputs,
            target_range,
        }
    }
}

impl RangeMapper for LinearRangeMapper {
    fn map(raw_input: u16) -> u16 {
        todo!()
    }

    fn map_inverted(raw_input: u16) -> u16 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn should_map_least_raw_input_value_correctly() {
        todo!()
    }

    #[test]
    fn should_map_max_raw_input_value_correctly() {
        todo!()
    }

    #[test]
    fn should_map_in_between_raw_input_values_correctly() {
        todo!()
    }

    #[test]
    fn should_map_least_raw_input_value_inverted_correctly() {
        todo!()
    }

    #[test]
    fn should_map_max_raw_input_value_inverted_correctly() {
        todo!()
    }

    #[test]
    fn should_map_in_between_raw_input_values_inverted_correctly() {
        todo!()
    }

    fn get_linear_range_mapper() -> LinearRangeMapper {
        let raw_inputs: RawInputs = RawInputs {
            low: 1000,
            mid: 2000,
            high: 3000,
        };

        let target_range: OutputRange = OutputRange { low: 0, high: 1024 };

        LinearRangeMapper {
            raw_inputs,
            target_range,
        }
    }
}
