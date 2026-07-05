use anyhow::Result;

pub struct AudioResampler {
    input_buffer: Vec<f32>,
}

impl AudioResampler {
    pub fn new(_source_rate: usize, _target_rate: usize, _chunk_size: usize) -> Result<Self> {
        Ok(Self {
            input_buffer: Vec::new(),
        })
    }

    pub fn resample(&mut self, input: &[f32]) -> Result<Vec<f32>> {
        self.input_buffer.extend_from_slice(input);
        Ok(input.to_vec())
    }
}
