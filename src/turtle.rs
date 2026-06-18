use unsvg::Image;

pub struct Turtle {
    pub position: (f32, f32),
    pub heading: i32,
    pub is_pen_down: bool,
    pub color: usize,
    pub image: Image,
}

impl Turtle {
    /// Creates a new `Turtle` instance positioned at the center of the canvas.
    ///
    /// # Arguments
    ///
    /// * `width` - The width of the canvas in pixels.
    /// * `height` - The height of the canvas in pixels.
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            position: (width as f32 / 2.0, height as f32 / 2.0),
            heading: 0,
            is_pen_down: false,
            color: 7,  // Default color index
            image: Image::new(width, height),
        }
    }

    /// Moves the pen in a specified direction and length, drawing a line if the pen is down.
    ///
    /// # Arguments
    ///
    /// * `direction` - The direction to move the pen in. Positive values turn right, negative values turn left.
    /// * `length` - The length of the movement in pixels.
    ///
    /// # Returns
    ///
    /// A `Result` indicating success or an error message if drawing failed.
    pub fn move_pen(&mut self, direction: i32, length: f32) -> Result<(), &'static str> {
        // Calculate new heading based on direction
        let new_heading = self.heading + direction * 90;

        // Move and draw line if pen is down, otherwise just move
        self.position = if self.is_pen_down {
            self.image
                .draw_simple_line(
                    self.position.0,
                    self.position.1,
                    new_heading,
                    length,
                    unsvg::COLORS[self.color],
                )
                .map_err(|_| "Draw line error")?
        } else {
            unsvg::get_end_coordinates(self.position.0, self.position.1, new_heading, length)
        };

        Ok(())
    }
}
