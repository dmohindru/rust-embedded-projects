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
    fn map_value(&self, raw_input: u16) -> u16;
    fn map_value_inverted(&self, raw_input: u16) -> u16;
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
    fn map_value(&self, raw_input: u16) -> u16 {
        todo!()
    }

    fn map_value_inverted(&self, raw_input: u16) -> u16 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RAW_INPUTS: RawInputs = RawInputs {
        low: 1000,
        mid: 2000,
        high: 3000,
    };

    const TARGET_RANGE: OutputRange = OutputRange {
        low: 100,
        high: 200,
    };

    #[test]
    fn should_map_min_raw_input_value_correctly() {
        let mapper = get_linear_range_mapper();
        let mapped_value = mapper.map_value(1000);
        assert_eq!(100, mapped_value);
    }

    #[test]
    fn should_map_max_raw_input_value_correctly() {
        let mapper = get_linear_range_mapper();
        let mapped_value = mapper.map_value(3000);
        assert_eq!(200, mapped_value);
    }

    #[test]
    fn should_map_mid_raw_input_values_correctly() {
        let mapper = get_linear_range_mapper();
        let mapped_value = mapper.map_value(2000);
        assert_eq!(150, mapped_value);
    }

    #[test]
    fn should_map_in_between_raw_input_values_correctly() {
        let mapper = get_linear_range_mapper();
        let mapped_value = mapper.map_value(1500);
        assert_eq!(125, mapped_value);

        let mapper = get_linear_range_mapper();
        let mapped_value = mapper.map_value(2500);
        assert_eq!(175, mapped_value);
    }

    #[test]
    fn should_map_min_raw_input_value_inverted_correctly() {
        let mapper = get_linear_range_mapper();
        let mapped_value = mapper.map_value_inverted(1000);
        assert_eq!(200, mapped_value);
    }

    #[test]
    fn should_map_max_raw_input_value_inverted_correctly() {
        let mapper = get_linear_range_mapper();
        let mapped_value = mapper.map_value_inverted(3000);
        assert_eq!(100, mapped_value);
    }

    #[test]
    fn should_map_mid_raw_input_value_inverted_correctly() {
        let mapper = get_linear_range_mapper();
        let mapped_value = mapper.map_value_inverted(2000);
        assert_eq!(150, mapped_value);
    }

    #[test]
    fn should_map_in_between_raw_input_values_inverted_correctly() {
        let mapper = get_linear_range_mapper();
        let mapped_value = mapper.map_value_inverted(1500);
        assert_eq!(175, mapped_value);

        let mapper = get_linear_range_mapper();
        let mapped_value = mapper.map_value_inverted(2500);
        assert_eq!(125, mapped_value);
    }

    fn get_linear_range_mapper() -> LinearRangeMapper {
        LinearRangeMapper::new(RAW_INPUTS, TARGET_RANGE)
    }
}
