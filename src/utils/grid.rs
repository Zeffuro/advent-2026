pub struct ByteGrid<'a> {
    pub width: usize,
    pub height: usize,
    stride: usize,
    data: &'a [u8],
}

impl<'a> ByteGrid<'a> {
    pub fn from_input(input: &'a str) -> Self {
        let mut trimmed = input.as_bytes();
        while let Some(rest) = trimmed.strip_suffix(b"\r\n").or_else(|| trimmed.strip_suffix(b"\n"))
        {
            trimmed = rest;
        }

        if trimmed.is_empty() {
            return Self {
                width: 0,
                height: 0,
                stride: 0,
                data: &[],
            };
        }

        match trimmed.iter().position(|&byte| byte == b'\n') {
            Some(new_line) => {
                let has_carriage_return = new_line > 0 && trimmed[new_line - 1] == b'\r';
                let width = if has_carriage_return { new_line - 1 } else { new_line };
                let stride = new_line + 1;
                let height = (trimmed.len() + (stride - width)) / stride;
                Self {
                    width,
                    height,
                    stride,
                    data: trimmed,
                }
            }
            None => Self {
                width: trimmed.len(),
                height: 1,
                stride: trimmed.len(),
                data: trimmed,
            },
        }
    }

    #[inline]
    pub fn get(&self, row: usize, column: usize) -> Option<u8> {
        if row < self.height && column < self.width {
            Some(self.data[row * self.stride + column])
        } else {
            None
        }
    }

    #[inline]
    pub unsafe fn get_unchecked(&self, row: usize, column: usize) -> u8 {
        unsafe { *self.data.get_unchecked(row * self.stride + column) }
    }

    #[inline]
    pub fn row(&self, row: usize) -> &'a [u8] {
        let start = row * self.stride;
        &self.data[start..start + self.width]
    }
}