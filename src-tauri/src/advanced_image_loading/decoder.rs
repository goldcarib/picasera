use crate::advanced_image_loading::{ImageFormat, ImageSize, RawFormat};
use image::{DynamicImage, imageops::FilterType, GenericImageView};
use std::io::Cursor;
use std::path::Path;

/// Trait for image decoders
pub trait ImageDecoder: Send + Sync {
    fn decode(&self, data: &[u8]) -> Result<DynamicImage, String>;
    fn decode_to_size(&self, data: &[u8], max_size: u32) -> Result<DynamicImage, String>;
    fn supports_format(&self, format: ImageFormat) -> bool;
}

/// Standard image crate decoder with optimizations
pub struct StandardDecoder;

impl StandardDecoder {
    pub fn new() -> Self {
        Self
    }
    
    /// Apply EXIF orientation correction to an image
    fn apply_exif_orientation(&self, mut img: DynamicImage, data: &[u8]) -> DynamicImage {
        // Try to extract EXIF orientation
        if let Ok(exif_data) = exif::Reader::new().read_from_container(&mut Cursor::new(data)) {
            if let Some(orientation_field) = exif_data.get_field(exif::Tag::Orientation, exif::In::PRIMARY) {
                if let Some(orientation) = orientation_field.value.get_uint(0) {
                    match orientation {
                        2 => img = img.fliph(),
                        3 => img = img.rotate180(),
                        4 => img = img.flipv(),
                        5 => img = img.rotate90().fliph(),
                        6 => img = img.rotate90(),
                        7 => img = img.rotate270().fliph(),
                        8 => img = img.rotate270(),
                        _ => {} // No rotation needed for 1 or invalid values
                    }
                }
            }
        }
        img
    }
    
    /// Resize image maintaining aspect ratio
    fn resize_with_aspect_ratio(&self, img: DynamicImage, max_size: u32) -> DynamicImage {
        let (width, height) = img.dimensions();
        
        if width <= max_size && height <= max_size {
            return img;
        }
        
        let (new_width, new_height) = if width > height {
            let ratio = max_size as f32 / width as f32;
            (max_size, (height as f32 * ratio) as u32)
        } else {
            let ratio = max_size as f32 / height as f32;
            ((width as f32 * ratio) as u32, max_size)
        };
        
        // Use Triangle filter for good quality/speed balance
        img.resize(new_width, new_height, FilterType::Triangle)
    }
}

impl ImageDecoder for StandardDecoder {
    fn decode(&self, data: &[u8]) -> Result<DynamicImage, String> {
        let img = image::load_from_memory(data)
            .map_err(|e| format!("Failed to decode image: {}", e))?;
        
        // Apply EXIF orientation correction
        Ok(self.apply_exif_orientation(img, data))
    }
    
    fn decode_to_size(&self, data: &[u8], max_size: u32) -> Result<DynamicImage, String> {
        let img = self.decode(data)?;
        Ok(self.resize_with_aspect_ratio(img, max_size))
    }
    
    fn supports_format(&self, format: ImageFormat) -> bool {
        match format {
            ImageFormat::Jpeg => true,
            ImageFormat::Png => true,
            ImageFormat::Webp => true,
            ImageFormat::Heic => true,
            ImageFormat::Avif => true,
            ImageFormat::Tiff => true,
            ImageFormat::Raw(_) => false, // RAW formats need special handling
        }
    }
}

/// RAW image decoder using existing RAW processor
pub struct RawDecoder;

impl RawDecoder {
    pub fn new() -> Self {
        Self
    }
}

impl ImageDecoder for RawDecoder {
    fn decode(&self, _data: &[u8]) -> Result<DynamicImage, String> {
        // RAW decoding from memory is complex, typically need file path
        Err("RAW decoding from memory not supported, use decode_from_path".to_string())
    }
    
    fn decode_to_size(&self, _data: &[u8], _max_size: u32) -> Result<DynamicImage, String> {
        Err("RAW decoding from memory not supported, use decode_from_path".to_string())
    }
    
    fn supports_format(&self, format: ImageFormat) -> bool {
        matches!(format, ImageFormat::Raw(_))
    }
}

impl RawDecoder {
    /// Decode RAW image from file path
    pub fn decode_from_path(&self, path: &Path, max_size: Option<u32>) -> Result<DynamicImage, String> {
        use crate::raw_processor::RawProcessor;
        
        let processor = RawProcessor::new();
        
        if let Some(size) = max_size {
            processor.generate_raw_thumbnail(path, size)
        } else {
            // For full resolution, we'd need to implement full RAW processing
            // For now, generate a large thumbnail
            processor.generate_raw_thumbnail(path, 2048)
        }
    }
}

/// Decoder factory for format routing and optimization
pub struct DecoderFactory {
    standard_decoder: StandardDecoder,
    raw_decoder: RawDecoder,
    turbojpeg_available: bool,
}

impl DecoderFactory {
    pub fn new() -> Self {
        Self {
            standard_decoder: StandardDecoder::new(),
            raw_decoder: RawDecoder::new(),
            turbojpeg_available: cfg!(feature = "turbojpeg-support"),
        }
    }
    
    /// Create appropriate decoder for the given format
    pub fn create_decoder(&self, format: ImageFormat) -> Box<dyn ImageDecoder> {
        match format {
            ImageFormat::Raw(_) => Box::new(RawDecoder::new()),
            _ => Box::new(StandardDecoder::new()),
        }
    }
    
    /// Decode image with optimal decoder and target size
    pub fn decode_with_size(&self, path: &Path, data: &[u8], target_size: ImageSize) -> Result<DynamicImage, String> {
        // Detect format from file extension
        let format = self.detect_format(path)?;
        
        // Get target dimensions based on size tier
        let max_size = match target_size {
            ImageSize::Thumbnail => 400,
            ImageSize::Preview => 1080,
            ImageSize::Full => u32::MAX,
        };
        
        // Create appropriate decoder
        let decoder = self.create_decoder(format);
        
        // Decode with size constraint
        decoder.decode_to_size(data, max_size)
    }
    
    /// Detect image format from file extension
    fn detect_format(&self, path: &Path) -> Result<ImageFormat, String> {
        let extension = path
            .extension()
            .and_then(|ext| ext.to_str())
            .ok_or("No file extension")?
            .to_lowercase();

        match extension.as_str() {
            "jpg" | "jpeg" => Ok(ImageFormat::Jpeg),
            "png" => Ok(ImageFormat::Png),
            "webp" => Ok(ImageFormat::Webp),
            "heic" => Ok(ImageFormat::Heic),
            "avif" => Ok(ImageFormat::Avif),
            "tiff" | "tif" => Ok(ImageFormat::Tiff),
            "cr2" | "cr3" => Ok(ImageFormat::Raw(RawFormat::Canon)),
            "nef" | "nrw" => Ok(ImageFormat::Raw(RawFormat::Nikon)),
            "arw" | "srf" | "sr2" => Ok(ImageFormat::Raw(RawFormat::Sony)),
            "dng" => Ok(ImageFormat::Raw(RawFormat::Adobe)),
            "raf" => Ok(ImageFormat::Raw(RawFormat::Fujifilm)),
            "orf" => Ok(ImageFormat::Raw(RawFormat::Olympus)),
            "rw2" => Ok(ImageFormat::Raw(RawFormat::Panasonic)),
            "pef" | "ptx" => Ok(ImageFormat::Raw(RawFormat::Other)),
            "3fr" => Ok(ImageFormat::Raw(RawFormat::Other)),
            "iiq" => Ok(ImageFormat::Raw(RawFormat::Other)),
            "k25" | "kdc" => Ok(ImageFormat::Raw(RawFormat::Other)),
            "mrw" => Ok(ImageFormat::Raw(RawFormat::Other)),
            "raw" | "rwl" => Ok(ImageFormat::Raw(RawFormat::Other)),
            "x3f" => Ok(ImageFormat::Raw(RawFormat::Other)),
            _ => Ok(ImageFormat::Raw(RawFormat::Other)),
        }
    }
    
    /// Check if TurboJPEG is available
    pub fn is_turbojpeg_available(&self) -> bool {
        self.turbojpeg_available
    }

}

impl Default for DecoderFactory {
    fn default() -> Self {
        Self::new()
    }
}