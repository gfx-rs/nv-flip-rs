//! bindings to Nvidia Labs's [ꟻLIP] image comparison and error visualization library.
//!
//! This library allows you to visualize and reason about the human-noticable differences
//! between rendered images. Especially when comparing images that are noisy or other small
//! differences, FLIP's comparison can be more meaningful than a simple pixel-wise comparison.
//!
//! ![comp](https://raw.githubusercontent.com/NVlabs/flip/main/images/teaser.png)
//!
//! In order to keep a small dependency closure, this crate does not depend on `image`,
//! but interop is simple.
//!
//! # Example
//!
//! ```rust
//! // First we load the "reference image". This is the image we want to compare against.
//! //
//! // We make sure to turn the image into RGB8 as FLIP doesn't deal with alpha.
//! let ref_image_data = image::open("../etc/tree-ref.png").unwrap().into_rgb8();
//! let ref_image = nv_flip::FlipImageRgb8::with_data(
//!     ref_image_data.width(),
//!     ref_image_data.height(),
//!     &ref_image_data
//! );
//!
//! // We then load the "test image". This is the image we want to compare to the reference.
//! let test_image_data = image::open("../etc/tree-test.png").unwrap().into_rgb8();
//! let test_image = nv_flip::FlipImageRgb8::with_data(
//!     test_image_data.width(),
//!     test_image_data.height(),
//!     &test_image_data
//! );
//!
//! // We now run the comparison. This will produce a "error map" that that is the per-pixel
//! // visual difference between the two images between 0 and 1.
//! //
//! // The last parameter is the number of pixels per degree of visual angle. This is used
//! // to determine the size of imperfections that can be seen. See the `pixels_per_degree`
//! // for more information. By default this value is 67.0.
//! let error_map = nv_flip::flip(&ref_image, &test_image, nv_flip::DEFAULT_PIXELS_PER_DEGREE);
//!
//! // We can now visualize the error map using a LUT that maps the error value to a color.
//! let visualized = error_map.apply_color_lut(&nv_flip::magma_lut());
//!
//! // Finally we can the final image into an `image` crate image and save it.
//! let image = image::RgbImage::from_raw(
//!     visualized.width(),
//!     visualized.height(),
//!     visualized.to_vec()
//! ).unwrap();
//! # let _ = image;
//!
//! // We can get statistics about the error map by using their "Pool" type,
//! // which is essentially a weighted histogram.
//! let mut pool = nv_flip::FlipPool::from_image(&error_map);
//!
//! // These are the same statistics shown by the command line.
//! //
//! // The paper's writers recommend that, if you are to use a single number to
//! // represent the error, they recommend the mean.
//! println!("Mean: {}", pool.mean()); // 0.0 (min) = "no difference", 1.0 (max) = "completely different"
//! println!("Weighted median: {}", pool.get_percentile(0.5, true));
//! println!("1st weighted quartile: {}", pool.get_percentile(0.25, true));
//! println!("3rd weighted quartile: {}", pool.get_percentile(0.75, true));
//! println!("Min: {}", pool.min_value());
//! println!("Max: {}", pool.max_value());
//! ```
//! The result of this example looks like this:
//!
//! <!-- This table uses U+2800 BRAILLE PATTERN BLANK in the header make the images vaguely the same size. -->
//!
//! | Reference | ⠀⠀Test⠀⠀ | ⠀Result⠀ |
//! |:---------:|:---------:|:---------:|
//! | ![comp](https://raw.githubusercontent.com/gfx-rs/nv-flip-rs/trunk/etc/tree-ref.png) | ![comp](https://raw.githubusercontent.com/gfx-rs/nv-flip-rs/trunk/etc/tree-test.png)  | ![comp](https://raw.githubusercontent.com/gfx-rs/nv-flip-rs/trunk/etc/tree-comparison-cli.png) |
//!
//! # License
//!
//! The binding and rust interop code is tri-licensed under MIT, Apache-2.0, and ZLib.
//!
//! The ꟻLIP library itself is licensed under the BSD-3-Clause license.
//!
//! The example images used are licensed under the [Unsplash License].
//!
//! [ꟻLIP]: https://github.com/NVlabs/flip
//! [Unsplash License]: https://unsplash.com/license

use std::marker::PhantomData;

pub use nv_flip_sys::{pixels_per_degree, DEFAULT_PIXELS_PER_DEGREE};

/// 2D FLIP image that is accessed as Rgb8.
///
/// Internally this is Rgb32f, but the values are converted when read.
pub struct FlipImageRgb8 {
    inner: *mut nv_flip_sys::FlipImageColor3,
    width: u32,
    height: u32,
}

unsafe impl Send for FlipImageRgb8 {}
unsafe impl Sync for FlipImageRgb8 {}

impl Clone for FlipImageRgb8 {
    fn clone(&self) -> Self {
        let inner = unsafe { nv_flip_sys::flip_image_color3_clone(self.inner) };
        assert!(!inner.is_null());
        Self {
            inner,
            width: self.width,
            height: self.height,
        }
    }
}

impl FlipImageRgb8 {
    /// Create a new image with the given dimensions and zeroed contents.
    pub fn new(width: u32, height: u32) -> Self {
        let inner = unsafe { nv_flip_sys::flip_image_color3_new(width, height, std::ptr::null()) };
        assert!(!inner.is_null());
        Self {
            inner,
            width,
            height,
        }
    }

    /// Creates a new image with the given dimensions and copies the data into it.
    ///
    /// The data must be in Rgb8 format. Do not include alpha.
    ///
    /// Data is expected in row-major orderm from the top left, tightly packed.
    ///
    /// # Panics
    ///
    /// - If the data is not large enough to fill the image.
    pub fn with_data(width: u32, height: u32, data: &[u8]) -> Self {
        assert!(data.len() >= width as usize * height as usize * 3);
        let inner = unsafe { nv_flip_sys::flip_image_color3_new(width, height, data.as_ptr()) };
        assert!(!inner.is_null());
        Self {
            inner,
            width,
            height,
        }
    }

    /// Extracts the data from the image and returns it as a vector.
    ///
    /// Data is returned in row-major order, from the top left, tightly packed.
    pub fn to_vec(&self) -> Vec<u8> {
        let mut data = vec![0u8; self.width as usize * self.height as usize * 3];
        unsafe {
            nv_flip_sys::flip_image_color3_get_data(self.inner, data.as_mut_ptr());
        }
        data
    }

    /// Returns the width of the image.
    pub fn width(&self) -> u32 {
        self.width
    }

    /// Returns the height of the image.
    pub fn height(&self) -> u32 {
        self.height
    }
}

impl Drop for FlipImageRgb8 {
    fn drop(&mut self) {
        unsafe {
            nv_flip_sys::flip_image_color3_free(self.inner);
        }
    }
}

/// 2D FLIP image that stores a single float per pixel.
pub struct FlipImageFloat {
    inner: *mut nv_flip_sys::FlipImageFloat,
    width: u32,
    height: u32,
}

unsafe impl Send for FlipImageFloat {}
unsafe impl Sync for FlipImageFloat {}

impl Clone for FlipImageFloat {
    fn clone(&self) -> Self {
        // SAFETY: The clone function does not mutate the image, despite taking a mutable pointer.
        let inner = unsafe { nv_flip_sys::flip_image_float_clone(self.inner) };
        assert!(!inner.is_null());
        Self {
            inner,
            width: self.width,
            height: self.height,
        }
    }
}

impl FlipImageFloat {
    /// Create a new image with the given dimensions and zeroed contents.
    pub fn new(width: u32, height: u32) -> Self {
        let inner = unsafe { nv_flip_sys::flip_image_float_new(width, height, std::ptr::null()) };
        assert!(!inner.is_null());
        Self {
            inner,
            width,
            height,
        }
    }

    /// Creates a new image with the given dimensions and copies the data into it.
    ///
    /// Data is expected in row-major order, from the top left, tightly packed.
    ///
    /// # Panics
    ///
    /// - If the data is not large enough to fill the image.
    pub fn with_data(width: u32, height: u32, data: &[f32]) -> Self {
        assert!(data.len() >= width as usize * height as usize);
        let inner = unsafe { nv_flip_sys::flip_image_float_new(width, height, data.as_ptr()) };
        assert!(!inner.is_null());
        Self {
            inner,
            width,
            height,
        }
    }

    /// Applies the given 1D color lut to turn this single channel values into 3 channel values.
    ///
    /// Applies the following algorithm to each pixel:
    ///
    /// ```text
    /// value_mapping[(pixel_value * 255).round() % value_mapping.width()]
    /// ```
    pub fn apply_color_lut(&self, value_mapping: &FlipImageRgb8) -> FlipImageRgb8 {
        let output = FlipImageRgb8::new(self.width, self.height);
        unsafe {
            nv_flip_sys::flip_image_color3_color_map(output.inner, self.inner, value_mapping.inner);
        }
        output
    }

    /// Converts the image to a color image by copying the single channel value to all 3 channels.
    pub fn to_color3(&self) -> FlipImageRgb8 {
        let color3 = FlipImageRgb8::new(self.width, self.height);
        unsafe {
            nv_flip_sys::flip_image_float_copy_float_to_color3(self.inner, color3.inner);
        }
        color3
    }

    /// Extracts the data from the image and returns it as a vector.
    ///
    /// Data is returned in row-major order, from the top left, tightly packed.
    pub fn to_vec(&self) -> Vec<f32> {
        let mut data = vec![0f32; self.width as usize * self.height as usize];
        unsafe {
            nv_flip_sys::flip_image_float_get_data(self.inner, data.as_mut_ptr());
        }
        data
    }

    /// Returns the width of the image.
    pub fn width(&self) -> u32 {
        self.width
    }

    /// Returns the height of the image.
    pub fn height(&self) -> u32 {
        self.height
    }
}

impl Drop for FlipImageFloat {
    fn drop(&mut self) {
        unsafe {
            nv_flip_sys::flip_image_float_free(self.inner);
        }
    }
}

/// Generates a 1D lut using the builtin magma colormap for mapping error values to colors.
pub fn magma_lut() -> FlipImageRgb8 {
    let inner = unsafe { nv_flip_sys::flip_image_color3_magma_map() };
    assert!(!inner.is_null());
    FlipImageRgb8 {
        inner,
        width: 256,
        height: 1,
    }
}

/// Generates a 1D lut using the builtin viridis colormap.
///
/// Upstream FLIP uses this to visualize the exposure map produced by [`flip_hdr`].
pub fn viridis_lut() -> FlipImageRgb8 {
    let inner = unsafe { nv_flip_sys::flip_image_color3_viridis_map() };
    assert!(!inner.is_null());
    FlipImageRgb8 {
        inner,
        width: 256,
        height: 1,
    }
}

/// Performs a FLIP comparison between the two images.
///
/// The images must be the same size.
///
/// Images are assumed to be in the sRGB color space.
///
/// Returns an error map image, where each pixel represents the error between the two images
/// at that location between 0 and 1.
///
/// The pixels_per_degree parameter is used to determine the sensitivity to differences. See the
/// documentation for [`DEFAULT_PIXELS_PER_DEGREE`] and [`pixels_per_degree`] for more information.
///
/// For HDR images, use [`flip_hdr`].
///
/// # Panics
///
/// - If the images are not the same size.
pub fn flip(
    reference_image: &FlipImageRgb8,
    test_image: &FlipImageRgb8,
    pixels_per_degree: f32,
) -> FlipImageFloat {
    assert_eq!(
        reference_image.width(),
        test_image.width(),
        "Width mismatch between reference and test image"
    );
    assert_eq!(
        reference_image.height(),
        test_image.height(),
        "Height mismatch between reference and test image"
    );

    let error_map = FlipImageFloat::new(reference_image.width(), reference_image.height());
    unsafe {
        nv_flip_sys::flip_image_float_flip(
            error_map.inner,
            reference_image.inner,
            test_image.inner,
            pixels_per_degree,
        );
    }
    error_map
}

/// 2D FLIP image holding linear RGB floats, used as input to [`flip_hdr`].
///
/// Values are not clamped and may exceed 1.0, as in an HDR render or an EXR file.
pub struct FlipImageRgbF32 {
    inner: *mut nv_flip_sys::FlipImageColor3,
    width: u32,
    height: u32,
}

unsafe impl Send for FlipImageRgbF32 {}
unsafe impl Sync for FlipImageRgbF32 {}

impl Clone for FlipImageRgbF32 {
    fn clone(&self) -> Self {
        let inner = unsafe { nv_flip_sys::flip_image_color3_clone(self.inner) };
        assert!(!inner.is_null());
        Self {
            inner,
            width: self.width,
            height: self.height,
        }
    }
}

impl FlipImageRgbF32 {
    /// Create a new image with the given dimensions and zeroed contents.
    pub fn new(width: u32, height: u32) -> Self {
        let inner =
            unsafe { nv_flip_sys::flip_image_color3_new_f32(width, height, std::ptr::null()) };
        assert!(!inner.is_null());
        Self {
            inner,
            width,
            height,
        }
    }

    /// Creates a new image with the given dimensions and copies the data into it.
    ///
    /// The data must be linear RGB, 3 floats per pixel. Do not include alpha.
    ///
    /// Data is expected in row-major order, from the top left, tightly packed.
    ///
    /// # Panics
    ///
    /// - If the data is not large enough to fill the image.
    pub fn with_data(width: u32, height: u32, data: &[f32]) -> Self {
        assert!(data.len() >= width as usize * height as usize * 3);
        let inner = unsafe { nv_flip_sys::flip_image_color3_new_f32(width, height, data.as_ptr()) };
        assert!(!inner.is_null());
        Self {
            inner,
            width,
            height,
        }
    }

    /// Extracts the data from the image and returns it as a vector.
    ///
    /// Data is returned in row-major order, from the top left, tightly packed.
    pub fn to_vec(&self) -> Vec<f32> {
        let mut data = vec![0f32; self.width as usize * self.height as usize * 3];
        unsafe {
            nv_flip_sys::flip_image_color3_get_data_f32(self.inner, data.as_mut_ptr());
        }
        data
    }

    /// Returns the width of the image.
    pub fn width(&self) -> u32 {
        self.width
    }

    /// Returns the height of the image.
    pub fn height(&self) -> u32 {
        self.height
    }

    /// Computes the start and stop exposures that [`flip_hdr`] uses by default when this
    /// image is the reference.
    ///
    /// Returns `None` if they can't be determined, which happens when the image is empty
    /// or has no pixel with positive luminance (for example, when it is completely black).
    pub fn compute_exposures(&self, tonemapper: Tonemapper) -> Option<(f32, f32)> {
        let (start, stop) = self.compute_exposures_raw(tonemapper);
        (start.is_finite() && stop.is_finite()).then_some((start, stop))
    }

    /// Like [`Self::compute_exposures`], but returns each exposure as computed by upstream,
    /// which is non-finite when it couldn't be determined.
    fn compute_exposures_raw(&self, tonemapper: Tonemapper) -> (f32, f32) {
        let mut start = 0.0;
        let mut stop = 0.0;
        // SAFETY: Computing exposures does not mutate the image, despite taking a mutable pointer.
        unsafe {
            nv_flip_sys::flip_image_color3_compute_exposures(
                self.inner,
                tonemapper.to_sys(),
                &mut start,
                &mut stop,
            );
        }
        (start, stop)
    }
}

impl Drop for FlipImageRgbF32 {
    fn drop(&mut self) {
        unsafe {
            nv_flip_sys::flip_image_color3_free(self.inner);
        }
    }
}

/// Tone mapper HDR-FLIP applies to each exposure before comparing it.
///
/// Pick the one closest to what will be used to display the images.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Tonemapper {
    /// ACES filmic curve. Upstream FLIP's default.
    #[default]
    Aces,
    /// Hable (Uncharted 2) filmic curve.
    Hable,
    /// Reinhard curve.
    Reinhard,
}

impl Tonemapper {
    fn to_sys(self) -> u32 {
        match self {
            Tonemapper::Aces => nv_flip_sys::FLIP_TONEMAPPER_ACES,
            Tonemapper::Hable => nv_flip_sys::FLIP_TONEMAPPER_HABLE,
            Tonemapper::Reinhard => nv_flip_sys::FLIP_TONEMAPPER_REINHARD,
        }
    }
}

/// Settings for [`flip_hdr`].
///
/// HDR-FLIP evaluates LDR-FLIP at `num_exposures` evenly spaced exposures between
/// `start_exposure` and `stop_exposure` (in stops), and keeps the maximum error per pixel.
/// Any exposure setting left as `None` is computed from the reference image, as upstream FLIP does.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HdrFlipParameters {
    /// See [`DEFAULT_PIXELS_PER_DEGREE`] and [`pixels_per_degree`].
    pub pixels_per_degree: f32,
    /// Tone mapper applied to each exposure.
    pub tonemapper: Tonemapper,
    /// Lowest exposure, in stops.
    pub start_exposure: Option<f32>,
    /// Highest exposure, in stops.
    pub stop_exposure: Option<f32>,
    /// Number of exposures to evaluate, including the start and stop. Must be at least 2.
    ///
    /// Defaults to one per stop, with a minimum of 2.
    pub num_exposures: Option<u32>,
}

impl Default for HdrFlipParameters {
    fn default() -> Self {
        Self {
            pixels_per_degree: DEFAULT_PIXELS_PER_DEGREE,
            tonemapper: Tonemapper::default(),
            start_exposure: None,
            stop_exposure: None,
            num_exposures: None,
        }
    }
}

/// Result of [`flip_hdr`].
pub struct HdrFlipOutput {
    /// Per-pixel error between 0 and 1: the maximum over all evaluated exposures.
    pub error_map: FlipImageFloat,
    /// Per-pixel exposure index that produced the maximum error, normalized to 0..=1
    /// (0 is `start_exposure`, 1 is `stop_exposure`). [`viridis_lut`] is the usual
    /// way to visualize it.
    pub exposure_map: FlipImageFloat,
    /// The start exposure that was used.
    pub start_exposure: f32,
    /// The stop exposure that was used.
    pub stop_exposure: f32,
    /// The number of exposures that were evaluated.
    pub num_exposures: u32,
}

/// Why [`flip_hdr`] couldn't run.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum HdrFlipError {
    /// The start or stop exposure was left unset, but couldn't be computed because the
    /// reference image is empty or has no pixel with positive luminance (for example,
    /// it is completely black). Set it explicitly.
    ExposureNotComputable,
    /// The start or stop exposure is NaN or infinite, or the range between them is too
    /// large to represent.
    NonFiniteExposure,
    /// The pixels per degree is not a finite, positive number.
    InvalidPixelsPerDegree(f32),
    /// The start exposure is greater than the stop exposure.
    InvalidExposureRange {
        /// The start exposure that would have been used.
        start: f32,
        /// The stop exposure that would have been used.
        stop: f32,
    },
    /// Fewer than 2 exposures were requested.
    TooFewExposures(u32),
}

impl std::fmt::Display for HdrFlipError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            HdrFlipError::ExposureNotComputable => write!(
                f,
                "exposures could not be computed from an empty or completely black reference image"
            ),
            HdrFlipError::NonFiniteExposure => {
                write!(f, "exposures and the range between them must be finite")
            }
            HdrFlipError::InvalidPixelsPerDegree(ppd) => {
                write!(
                    f,
                    "pixels per degree must be finite and positive, got {ppd}"
                )
            }
            HdrFlipError::InvalidExposureRange { start, stop } => write!(
                f,
                "start exposure ({start}) must not be greater than stop exposure ({stop})"
            ),
            HdrFlipError::TooFewExposures(count) => {
                write!(f, "at least 2 exposures are required, got {count}")
            }
        }
    }
}

impl std::error::Error for HdrFlipError {}

/// Performs an HDR-FLIP comparison between the two images.
///
/// The images must be the same size, and contain linear RGB values, which may exceed 1.0.
///
/// For LDR (sRGB, 8-bit) images, use [`flip`].
///
/// # Errors
///
/// See [`HdrFlipError`].
///
/// # Panics
///
/// - If the images are not the same size.
pub fn flip_hdr(
    reference_image: &FlipImageRgbF32,
    test_image: &FlipImageRgbF32,
    parameters: &HdrFlipParameters,
) -> Result<HdrFlipOutput, HdrFlipError> {
    assert_eq!(
        reference_image.width(),
        test_image.width(),
        "Width mismatch between reference and test image"
    );
    assert_eq!(
        reference_image.height(),
        test_image.height(),
        "Height mismatch between reference and test image"
    );

    // Resolve and validate everything here: upstream terminates the process on a bad range.
    let (start_exposure, stop_exposure) =
        match (parameters.start_exposure, parameters.stop_exposure) {
            (Some(start), Some(stop)) => (start, stop),
            (start, stop) => {
                // Only the exposures left unset need to be computable: a black reference
                // still yields a finite stop exposure.
                let (computed_start, computed_stop) =
                    reference_image.compute_exposures_raw(parameters.tonemapper);
                let resolve = |value: Option<f32>, computed: f32| match value {
                    Some(value) => Ok(value),
                    None if computed.is_finite() => Ok(computed),
                    None => Err(HdrFlipError::ExposureNotComputable),
                };
                (
                    resolve(start, computed_start)?,
                    resolve(stop, computed_stop)?,
                )
            }
        };
    if !start_exposure.is_finite()
        || !stop_exposure.is_finite()
        || !(stop_exposure - start_exposure).is_finite()
    {
        return Err(HdrFlipError::NonFiniteExposure);
    }
    if !(parameters.pixels_per_degree.is_finite() && parameters.pixels_per_degree > 0.0) {
        return Err(HdrFlipError::InvalidPixelsPerDegree(
            parameters.pixels_per_degree,
        ));
    }
    if start_exposure > stop_exposure {
        return Err(HdrFlipError::InvalidExposureRange {
            start: start_exposure,
            stop: stop_exposure,
        });
    }
    let num_exposures = parameters
        .num_exposures
        .unwrap_or_else(|| (stop_exposure - start_exposure).ceil().max(2.0) as u32);
    if num_exposures < 2 {
        return Err(HdrFlipError::TooFewExposures(num_exposures));
    }
    // Upstream counts exposures with an int.
    let num_exposures = num_exposures.min(i32::MAX as u32);

    let error_map = FlipImageFloat::new(reference_image.width(), reference_image.height());
    let exposure_map = FlipImageFloat::new(reference_image.width(), reference_image.height());
    unsafe {
        nv_flip_sys::flip_image_float_flip_hdr(
            error_map.inner,
            exposure_map.inner,
            reference_image.inner,
            test_image.inner,
            parameters.pixels_per_degree,
            start_exposure,
            stop_exposure,
            num_exposures as i32,
            parameters.tonemapper.to_sys(),
        );
    }

    Ok(HdrFlipOutput {
        error_map,
        exposure_map,
        start_exposure,
        stop_exposure,
        num_exposures,
    })
}

/// Bucket based histogram used internally by [`FlipPool`].
///
/// Generally you should not need to use this directly and any mutating
/// operations are unsafe to prevent violating FlipPool invariants.
pub struct FlipHistogram<'a> {
    inner: *mut nv_flip_sys::FlipImageHistogramRef,
    _phantom: PhantomData<&'a ()>,
}

unsafe impl Send for FlipHistogram<'_> {}
unsafe impl Sync for FlipHistogram<'_> {}

impl FlipHistogram<'_> {
    /// Returns the difference between the maximum and minimum bucket values.
    pub fn bucket_size(&self) -> usize {
        unsafe { nv_flip_sys::flip_image_histogram_ref_get_bucket_size(self.inner) }
    }

    /// Returns the index of the lowest bucket currently in use.
    ///
    /// If no buckets are in use, returns None.
    pub fn bucket_id_min(&self) -> Option<usize> {
        let value = unsafe { nv_flip_sys::flip_image_histogram_ref_get_bucket_id_min(self.inner) };
        if value == usize::MAX {
            None
        } else {
            Some(value)
        }
    }

    /// Returns the index of the highest bucket currently in use.
    ///
    /// If no buckets are in use, returns 0.
    pub fn bucket_id_max(&self) -> usize {
        unsafe { nv_flip_sys::flip_image_histogram_ref_get_bucket_id_max(self.inner) }
    }

    /// Returns the amount of values contained within a given bucket.
    ///
    /// # Panics
    ///
    /// - If the bucket_id is out of bounds.
    pub fn bucket_value_count(&self, bucket_id: usize) -> usize {
        assert!(bucket_id < self.bucket_count());
        unsafe { nv_flip_sys::flip_image_histogram_ref_get_bucket_value(self.inner, bucket_id) }
    }

    /// Returns the amount of buckets in the histogram.
    pub fn bucket_count(&self) -> usize {
        unsafe { nv_flip_sys::flip_image_histogram_ref_size(self.inner) }
    }

    /// Returns the smallest value the histogram can handle.
    pub fn minimum_allowed_value(&self) -> f32 {
        unsafe { nv_flip_sys::flip_image_histogram_ref_get_min_value(self.inner) }
    }

    /// Returns the largest value the histogram can handle.
    pub fn maximum_allowed_value(&self) -> f32 {
        unsafe { nv_flip_sys::flip_image_histogram_ref_get_max_value(self.inner) }
    }

    /// Clears the histogram of all values
    ///
    /// # Safety
    ///
    /// Due to the many invariants between the histogram and the pool,
    /// we do not provide any safty guarentees when mutating the histogram.
    pub unsafe fn clear(&mut self) {
        unsafe {
            nv_flip_sys::flip_image_histogram_ref_clear(self.inner);
        }
    }

    /// Resizes the histogram to have `bucket_size` buckets.
    ///
    /// # Safety
    ///
    /// Due to the many invariants between the histogram and the pool,
    /// we do not provide any safty guarentees when mutating the histogram.
    pub unsafe fn resize(&mut self, bucket_size: usize) {
        unsafe {
            nv_flip_sys::flip_image_histogram_ref_resize(self.inner, bucket_size);
        }
    }

    /// Returns which bucket a given value would fall into.
    pub fn bucket_id(&self, value: f32) -> usize {
        unsafe { nv_flip_sys::flip_image_histogram_ref_value_bucket_id(self.inner, value) }
    }

    /// Includes `count` instances of the following `value` in the histogram.
    ///
    /// # Safety
    ///
    /// Due to the many invariants between the histogram and the pool,
    /// we do not provide any safty guarentees when mutating the histogram.
    pub unsafe fn include_value(&mut self, value: f32, count: usize) {
        unsafe {
            nv_flip_sys::flip_image_histogram_ref_inc_value(self.inner, value, count);
        }
    }

    /// Includes one instance of each value in the given image in the histogram.
    ///
    /// # Safety
    ///
    /// Due to the many invariants between the histogram and the pool,
    /// we do not provide any safty guarentees when mutating the histogram.
    pub unsafe fn include_image(&mut self, image: &FlipImageFloat) {
        unsafe {
            nv_flip_sys::flip_image_histogram_ref_inc_image(self.inner, image.inner);
        }
    }
}

impl Drop for FlipHistogram<'_> {
    fn drop(&mut self) {
        unsafe {
            nv_flip_sys::flip_image_histogram_ref_free(self.inner);
        }
    }
}

/// Histogram-like value pool for determining if error map has significant differences.
///
/// This is how you can programmatically determine if images count as different.
pub struct FlipPool {
    inner: *mut nv_flip_sys::FlipImagePool,
    values_added: usize,
}

unsafe impl Send for FlipPool {}
unsafe impl Sync for FlipPool {}

impl FlipPool {
    /// Creates a new pool with 100 buckets.
    pub fn new() -> Self {
        Self::with_buckets(100)
    }

    /// Creates a new pool with the given amount of buckets.
    pub fn with_buckets(bucket_count: usize) -> Self {
        let inner = unsafe { nv_flip_sys::flip_image_pool_new(bucket_count) };
        assert!(!inner.is_null());
        Self {
            inner,
            values_added: 0,
        }
    }

    /// Creates a new pool and initializes the buckets with the values given image.
    pub fn from_image(image: &FlipImageFloat) -> Self {
        let mut pool = Self::new();
        pool.update_with_image(image);
        pool
    }

    /// Accesses the internal histogram of the pool.
    pub fn histogram(&mut self) -> FlipHistogram<'_> {
        let inner = unsafe { nv_flip_sys::flip_image_pool_get_histogram(self.inner) };
        assert!(!inner.is_null());
        FlipHistogram {
            inner,
            _phantom: PhantomData,
        }
    }

    /// Gets the minimum value stored in the pool.
    ///
    /// Returns `0.0` if no values have been added to the pool.
    pub fn min_value(&self) -> f32 {
        if self.values_added == 0 {
            return 0.0;
        }
        unsafe { nv_flip_sys::flip_image_pool_get_min_value(self.inner) }
    }

    /// Gets the maximum value stored in the pool.
    ///
    /// Returns `0.0` if no values have been added to the pool.
    /// Returns at most `1.0`.
    pub fn max_value(&self) -> f32 {
        if self.values_added == 0 {
            return 0.0;
        }
        unsafe { nv_flip_sys::flip_image_pool_get_max_value(self.inner) }
    }

    /// Gets the mean value stored in the pool.
    ///
    /// - `0.0` means "no difference"
    /// - `1.0` means "completely different"
    pub fn mean(&self) -> f32 {
        // Avoid div by zero in body.
        if self.values_added == 0 {
            return 0.0;
        }
        unsafe { nv_flip_sys::flip_image_pool_get_mean(self.inner) }
    }

    /// Gets the given weighted percentile [0.0, 1.0] from the pool.
    ///
    /// I currently do not understand the difference between this and [`Self::get_percentile`] with weighted = true,
    /// except that this function uses doubles and doesn't require mutation of internal state.
    ///
    /// Returns 0.0 if no values have been added to the pool.
    pub fn get_weighted_percentile(&self, percentile: f64) -> f64 {
        if self.values_added == 0 {
            return 0.0;
        }
        let bounds_percentile = f64::clamp(percentile, 0.0, next_f64_down(1.0));
        unsafe {
            nv_flip_sys::flip_image_pool_get_weighted_percentile(self.inner, bounds_percentile)
        }
    }

    /// Get the value of the given percentile [0.0, 1.0] from the pool.
    ///
    /// If `weighted` is true, is almost equivalent to [`Self::get_weighted_percentile`].
    ///
    /// Returns 0.0 if no values have been added to the pool.
    pub fn get_percentile(&mut self, percentile: f32, weighted: bool) -> f32 {
        // Avoids a division by zero when bounds checking.
        if self.values_added == 0 {
            return 0.0;
        }
        // The implementaion doesn't actually do any bounds checking on the percentile,
        // so we need to do it here, including tracking count of values added.
        let bounds_percentile =
            f32::clamp(percentile, 0.0, 1.0 - (self.values_added as f32).recip());
        // Replicates the indexing behavior of the C++ implementation.
        debug_assert!(
            (f32::ceil(bounds_percentile * self.values_added as f32) as usize) < self.values_added
        );
        unsafe {
            nv_flip_sys::flip_image_pool_get_percentile(self.inner, bounds_percentile, weighted)
        }
    }

    /// Updates the given pool with the contents of the given image.
    pub fn update_with_image(&mut self, image: &FlipImageFloat) {
        unsafe {
            nv_flip_sys::flip_image_pool_update_image(self.inner, image.inner);
        }
        self.values_added += image.width() as usize * image.height() as usize;
    }

    /// Clears the pool.
    pub fn clear(&mut self) {
        unsafe {
            nv_flip_sys::flip_image_pool_clear(self.inner);
        }
        self.values_added = 0;
    }
}

impl Default for FlipPool {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for FlipPool {
    fn drop(&mut self) {
        unsafe {
            nv_flip_sys::flip_image_pool_free(self.inner);
        }
    }
}

// This next_f64_down impl only works for positive, normal values that are
// more than one ulp away from f64::MIN_POSITIVE.
fn next_f64_down(value: f64) -> f64 {
    f64::from_bits(value.to_bits() - 1)
}

#[cfg(test)]
mod tests {
    pub use super::*;
    use float_eq::assert_float_eq;

    /// Expected values come from upstream FLIP's own test suite (`src/tests/test.py`).
    #[test]
    fn hdr_end_to_end() {
        let load = |path| {
            let image = image::open(path).unwrap().into_rgb32f();
            FlipImageRgbF32::with_data(image.width(), image.height(), &image)
        };
        let reference_image = load("../nv-flip-sys/extern/images/reference.exr");
        let test_image = load("../nv-flip-sys/extern/images/test.exr");

        let parameters = HdrFlipParameters {
            pixels_per_degree: pixels_per_degree(0.7, 3840.0, 0.7),
            ..Default::default()
        };
        let output = flip_hdr(&reference_image, &test_image, &parameters).unwrap();

        assert_float_eq!(output.start_exposure, -12.5423, abs <= 0.0001);
        assert_float_eq!(output.stop_exposure, 0.9427, abs <= 0.0001);
        assert_eq!(output.num_exposures, 14);

        let pool = FlipPool::from_image(&output.error_map);
        assert_float_eq!(pool.mean(), 0.283547, abs <= 0.000_001);
    }

    #[test]
    fn hdr_parameter_validation() {
        let black = FlipImageRgbF32::new(4, 4);
        assert_eq!(black.compute_exposures(Tonemapper::Aces), None);
        assert_eq!(
            flip_hdr(&black, &black, &HdrFlipParameters::default()).err(),
            Some(HdrFlipError::ExposureNotComputable)
        );
        // Only the start exposure is uncomputable for a black reference.
        let start_only = HdrFlipParameters {
            start_exposure: Some(-2.0),
            ..Default::default()
        };
        assert!(flip_hdr(&black, &black, &start_only).is_ok());

        let explicit = HdrFlipParameters {
            start_exposure: Some(-1.0),
            stop_exposure: Some(1.0),
            ..Default::default()
        };
        let overflowing = HdrFlipParameters {
            start_exposure: Some(-f32::MAX),
            stop_exposure: Some(f32::MAX),
            ..explicit
        };
        assert_eq!(
            flip_hdr(&black, &black, &overflowing).err(),
            Some(HdrFlipError::NonFiniteExposure)
        );
        for ppd in [0.0, -67.0, f32::NAN] {
            let bad_ppd = HdrFlipParameters {
                pixels_per_degree: ppd,
                ..explicit
            };
            assert!(matches!(
                flip_hdr(&black, &black, &bad_ppd),
                Err(HdrFlipError::InvalidPixelsPerDegree(_))
            ));
        }
    }

    #[test]
    fn zeroed_init() {
        assert_eq!(FlipImageRgb8::new(10, 10).to_vec(), vec![0u8; 10 * 10 * 3]);
        assert_eq!(FlipImageFloat::new(10, 10).to_vec(), vec![0.0f32; 10 * 10]);
    }

    #[test]
    fn zero_size_pool_ops() {
        let mut pool = FlipPool::new();
        assert_eq!(pool.min_value(), 0.0);
        assert_eq!(pool.max_value(), 0.0);
        assert_eq!(pool.mean(), 0.0);
        assert_eq!(pool.get_percentile(0.0, false), 0.0);
        assert_eq!(pool.get_percentile(0.0, true), 0.0);
        assert_eq!(pool.get_weighted_percentile(0.0), 0.0);
    }

    #[test]
    fn end_to_end() {
        let reference_image = image::open("../etc/tree-ref.png").unwrap().into_rgb8();
        let reference_image = FlipImageRgb8::with_data(
            reference_image.width(),
            reference_image.height(),
            &reference_image,
        );

        let test_image = image::open("../etc/tree-test.png").unwrap().into_rgb8();
        let test_image =
            FlipImageRgb8::with_data(test_image.width(), test_image.height(), &test_image);

        let error_map = flip(&reference_image, &test_image, DEFAULT_PIXELS_PER_DEGREE);

        let mut pool = FlipPool::from_image(&error_map);

        let magma_lut = magma_lut();
        let color = error_map.apply_color_lut(&magma_lut);

        let image =
            image::RgbImage::from_raw(color.width(), color.height(), color.to_vec()).unwrap();

        let reference = image::open("../etc/tree-comparison-cli.png")
            .unwrap()
            .into_rgb8();

        for (a, b) in image.pixels().zip(reference.pixels()) {
            assert!(a.0[0].abs_diff(b.0[0]) <= 3);
            assert!(a.0[1].abs_diff(b.0[1]) <= 3);
            assert!(a.0[2].abs_diff(b.0[2]) <= 3);
        }

        // These numbers pulled directly from the command line tool
        const TOLERENCE: f32 = 0.000_1;
        assert_float_eq!(pool.mean(), 0.133285, abs <= TOLERENCE);
        assert_float_eq!(pool.get_percentile(0.25, true), 0.184924, abs <= TOLERENCE);
        assert_float_eq!(pool.get_percentile(0.50, true), 0.333241, abs <= TOLERENCE);
        assert_float_eq!(pool.get_percentile(0.75, true), 0.503441, abs <= TOLERENCE);
        assert_float_eq!(pool.min_value(), 0.000000, abs <= TOLERENCE);
        assert_float_eq!(pool.get_percentile(0.0, true), 0.000000, abs <= 0.001);
        assert_float_eq!(pool.max_value(), 0.983044, abs <= TOLERENCE);
        assert_float_eq!(pool.get_percentile(1.0, true), 0.983044, abs <= 0.001);
        assert_float_eq!(
            pool.get_weighted_percentile(0.25),
            0.184586,
            abs <= TOLERENCE as f64
        );
        assert_float_eq!(
            pool.get_weighted_percentile(0.50),
            0.333096,
            abs <= TOLERENCE as f64
        );
        assert_float_eq!(
            pool.get_weighted_percentile(0.75),
            0.503230,
            abs <= TOLERENCE as f64
        );

        let histogram = pool.histogram();
        assert_float_eq!(histogram.minimum_allowed_value(), 0.0, abs <= TOLERENCE);
        assert_float_eq!(histogram.maximum_allowed_value(), 1.0, abs <= TOLERENCE);
        drop(histogram);

        // Absurd values, trying to edge case the histogram
        assert_float_eq!(pool.get_percentile(-10000.0, false), 0.0, abs <= TOLERENCE);
        assert_float_eq!(pool.get_percentile(-10000.0, true), 0.0, abs <= TOLERENCE);
        assert_float_eq!(
            pool.get_percentile(10000.0, false),
            0.983044,
            abs <= TOLERENCE
        );
        assert_float_eq!(
            pool.get_percentile(10000.0, true),
            0.983044,
            abs <= TOLERENCE
        );
        assert_float_eq!(
            pool.get_weighted_percentile(-10000.0),
            0.0,
            abs <= TOLERENCE as _
        );
        assert_float_eq!(
            pool.get_weighted_percentile(10000.0),
            0.989999,
            abs <= TOLERENCE as _
        );
    }
}
