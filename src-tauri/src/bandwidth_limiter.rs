use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// Bandwidth limiter using token bucket algorithm
///
/// The token bucket algorithm works by:
/// 1. Maintaining a bucket of tokens (bytes)
/// 2. Refilling tokens at a constant rate (bytes per second)
/// 3. Consuming tokens when data is transferred
/// 4. Blocking/throttling when bucket is empty
#[derive(Debug, Clone)]
pub struct BandwidthLimiter {
    /// Maximum number of tokens (bytes) the bucket can hold
    capacity: Arc<Mutex<u64>>,
    /// Current number of tokens (bytes) available
    tokens: Arc<Mutex<f64>>,
    /// Rate at which tokens are refilled (bytes per second)
    refill_rate: Arc<Mutex<f64>>,
    /// Last time tokens were refilled
    last_refill: Arc<Mutex<Instant>>,
    /// Whether the limiter is enabled
    enabled: Arc<Mutex<bool>>,
}

impl BandwidthLimiter {
    /// Create a new bandwidth limiter
    ///
    /// # Arguments
    /// * `limit_mbps` - Upload speed limit in Mbps (0 = unlimited)
    ///
    /// # Returns
    /// * New BandwidthLimiter instance
    pub fn new(limit_mbps: u32) -> Self {
        let enabled = limit_mbps > 0;
        
        // Convert Mbps to bytes per second
        // 1 Mbps = 1,000,000 bits/sec = 125,000 bytes/sec
        let bytes_per_second = (limit_mbps as f64) * 125_000.0;
        
        // Set capacity to 1 second worth of data
        let capacity = bytes_per_second as u64;
        
        Self {
            capacity: Arc::new(Mutex::new(capacity)),
            tokens: Arc::new(Mutex::new(bytes_per_second)),
            refill_rate: Arc::new(Mutex::new(bytes_per_second)),
            last_refill: Arc::new(Mutex::new(Instant::now())),
            enabled: Arc::new(Mutex::new(enabled)),
        }
    }

    /// Create an unlimited bandwidth limiter (no throttling)
    pub fn unlimited() -> Self {
        Self::new(0)
    }

    /// Update the bandwidth limit
    ///
    /// # Arguments
    /// * `limit_mbps` - New upload speed limit in Mbps (0 = unlimited)
    pub fn set_limit(&self, limit_mbps: u32) -> Result<(), String> {
        let enabled = limit_mbps > 0;
        let bytes_per_second = (limit_mbps as f64) * 125_000.0;
        let capacity = bytes_per_second as u64;

        let mut enabled_lock = self.enabled.lock().map_err(|e| e.to_string())?;
        *enabled_lock = enabled;

        let mut capacity_lock = self.capacity.lock().map_err(|e| e.to_string())?;
        *capacity_lock = capacity;

        let mut refill_rate_lock = self.refill_rate.lock().map_err(|e| e.to_string())?;
        *refill_rate_lock = bytes_per_second;

        // Reset tokens to new capacity
        let mut tokens_lock = self.tokens.lock().map_err(|e| e.to_string())?;
        *tokens_lock = bytes_per_second;

        // Reset refill time
        let mut last_refill_lock = self.last_refill.lock().map_err(|e| e.to_string())?;
        *last_refill_lock = Instant::now();

        Ok(())
    }

    /// Get the current bandwidth limit in Mbps
    pub fn get_limit_mbps(&self) -> Result<u32, String> {
        let refill_rate = self.refill_rate.lock().map_err(|e| e.to_string())?;
        let mbps = (*refill_rate / 125_000.0) as u32;
        Ok(mbps)
    }

    /// Check if bandwidth limiting is enabled
    pub fn is_enabled(&self) -> Result<bool, String> {
        let enabled = self.enabled.lock().map_err(|e| e.to_string())?;
        Ok(*enabled)
    }

    /// Refill tokens based on elapsed time
    fn refill_tokens(&self) -> Result<(), String> {
        let mut last_refill = self.last_refill.lock().map_err(|e| e.to_string())?;
        let now = Instant::now();
        let elapsed = now.duration_since(*last_refill);

        // Calculate tokens to add based on elapsed time
        let refill_rate = self.refill_rate.lock().map_err(|e| e.to_string())?;
        let tokens_to_add = (*refill_rate) * elapsed.as_secs_f64();

        // Add tokens up to capacity
        let capacity = self.capacity.lock().map_err(|e| e.to_string())?;
        let mut tokens = self.tokens.lock().map_err(|e| e.to_string())?;
        *tokens = (*tokens + tokens_to_add).min(*capacity as f64);

        // Update last refill time
        *last_refill = now;

        Ok(())
    }

    /// Consume tokens for data transfer
    ///
    /// This method will block until enough tokens are available.
    /// If bandwidth limiting is disabled, it returns immediately.
    ///
    /// # Arguments
    /// * `bytes` - Number of bytes to transfer
    ///
    /// # Returns
    /// * `Ok(())` - Tokens consumed successfully
    /// * `Err(String)` - Error consuming tokens
    pub fn consume(&self, bytes: u64) -> Result<(), String> {
        // If not enabled, return immediately
        let enabled = self.enabled.lock().map_err(|e| e.to_string())?;
        if !*enabled {
            return Ok(());
        }
        drop(enabled);

        // If bytes is 0, nothing to consume
        if bytes == 0 {
            return Ok(());
        }

        loop {
            // Refill tokens
            self.refill_tokens()?;

            // Check if we have enough tokens
            let mut tokens = self.tokens.lock().map_err(|e| e.to_string())?;
            if *tokens >= bytes as f64 {
                // Consume tokens
                *tokens -= bytes as f64;
                return Ok(());
            }

            // Not enough tokens, calculate wait time
            let refill_rate = self.refill_rate.lock().map_err(|e| e.to_string())?;
            let tokens_needed = bytes as f64 - *tokens;
            let wait_seconds = tokens_needed / *refill_rate;
            drop(tokens);
            drop(refill_rate);

            // Wait for tokens to refill
            // Use a small sleep to avoid busy waiting
            let wait_duration = Duration::from_secs_f64(wait_seconds.min(0.1));
            std::thread::sleep(wait_duration);
        }
    }

    /// Consume tokens in chunks for large transfers
    ///
    /// This method breaks large transfers into smaller chunks to provide
    /// smoother throttling and allow for interruption.
    ///
    /// # Arguments
    /// * `total_bytes` - Total number of bytes to transfer
    /// * `chunk_size` - Size of each chunk (default: 64KB)
    ///
    /// # Returns
    /// * `Ok(())` - All tokens consumed successfully
    /// * `Err(String)` - Error consuming tokens
    pub fn consume_chunked(&self, total_bytes: u64, chunk_size: Option<u64>) -> Result<(), String> {
        let chunk_size = chunk_size.unwrap_or(64 * 1024); // Default 64KB chunks
        
        let mut remaining = total_bytes;
        while remaining > 0 {
            let chunk = remaining.min(chunk_size);
            self.consume(chunk)?;
            remaining -= chunk;
        }

        Ok(())
    }

    /// Get current available tokens (bytes)
    pub fn available_tokens(&self) -> Result<u64, String> {
        self.refill_tokens()?;
        let tokens = self.tokens.lock().map_err(|e| e.to_string())?;
        Ok(*tokens as u64)
    }

    /// Reset the limiter (refill to capacity)
    pub fn reset(&self) -> Result<(), String> {
        let capacity = self.capacity.lock().map_err(|e| e.to_string())?;
        let mut tokens = self.tokens.lock().map_err(|e| e.to_string())?;
        *tokens = *capacity as f64;

        let mut last_refill = self.last_refill.lock().map_err(|e| e.to_string())?;
        *last_refill = Instant::now();

        Ok(())
    }
}

impl Default for BandwidthLimiter {
    fn default() -> Self {
        Self::unlimited()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Instant;

    #[test]
    fn test_unlimited_limiter() {
        let limiter = BandwidthLimiter::unlimited();
        assert!(!limiter.is_enabled().unwrap());
        assert_eq!(limiter.get_limit_mbps().unwrap(), 0);

        // Should consume instantly without blocking
        let start = Instant::now();
        limiter.consume(1_000_000).unwrap();
        let elapsed = start.elapsed();
        
        // Should be nearly instant (less than 10ms)
        assert!(elapsed.as_millis() < 10);
    }

    #[test]
    fn test_limiter_creation() {
        let limiter = BandwidthLimiter::new(10); // 10 Mbps
        assert!(limiter.is_enabled().unwrap());
        assert_eq!(limiter.get_limit_mbps().unwrap(), 10);

        // 10 Mbps = 1,250,000 bytes/sec
        let capacity = limiter.capacity.lock().unwrap();
        assert_eq!(*capacity, 1_250_000);
    }

    #[test]
    fn test_set_limit() {
        let limiter = BandwidthLimiter::new(10);
        assert_eq!(limiter.get_limit_mbps().unwrap(), 10);

        limiter.set_limit(20).unwrap();
        assert_eq!(limiter.get_limit_mbps().unwrap(), 20);

        // Setting to 0 should disable
        limiter.set_limit(0).unwrap();
        assert!(!limiter.is_enabled().unwrap());
    }

    #[test]
    fn test_consume_small_amount() {
        let limiter = BandwidthLimiter::new(10); // 10 Mbps = 1,250,000 bytes/sec
        
        // Consuming small amount should be instant
        let start = Instant::now();
        limiter.consume(10_000).unwrap(); // 10 KB
        let elapsed = start.elapsed();
        
        // Should be nearly instant (less than 10ms)
        assert!(elapsed.as_millis() < 10);
    }

    #[test]
    fn test_consume_blocks_when_exceeds_capacity() {
        let limiter = BandwidthLimiter::new(1); // 1 Mbps = 125,000 bytes/sec
        
        // Consume more than capacity
        let start = Instant::now();
        limiter.consume(250_000).unwrap(); // 2 seconds worth of data
        let elapsed = start.elapsed();
        
        // Should take approximately 1 second (waiting for refill)
        // Allow some tolerance for timing variations
        assert!(elapsed.as_millis() >= 900);
        assert!(elapsed.as_millis() <= 1200);
    }

    #[test]
    fn test_refill_tokens() {
        let limiter = BandwidthLimiter::new(10); // 10 Mbps
        
        // Consume some tokens
        limiter.consume(500_000).unwrap();
        
        // Check available tokens (should be less than capacity)
        let available = limiter.available_tokens().unwrap();
        assert!(available < 1_250_000);
        
        // Wait for refill
        std::thread::sleep(Duration::from_millis(500));
        
        // Check available tokens again (should have increased)
        let available_after = limiter.available_tokens().unwrap();
        assert!(available_after > available);
    }

    #[test]
    fn test_reset() {
        let limiter = BandwidthLimiter::new(10);
        
        // Consume tokens
        limiter.consume(500_000).unwrap();
        
        // Reset
        limiter.reset().unwrap();
        
        // Should have full capacity
        let available = limiter.available_tokens().unwrap();
        assert_eq!(available, 1_250_000);
    }

    #[test]
    fn test_consume_chunked() {
        let limiter = BandwidthLimiter::new(10); // 10 Mbps
        
        // Consume in chunks
        let start = Instant::now();
        limiter.consume_chunked(100_000, Some(10_000)).unwrap();
        let elapsed = start.elapsed();
        
        // Should complete quickly for small total
        assert!(elapsed.as_millis() < 100);
    }

    #[test]
    fn test_available_tokens() {
        let limiter = BandwidthLimiter::new(10);
        
        // Initially should have full capacity
        let available = limiter.available_tokens().unwrap();
        assert_eq!(available, 1_250_000);
        
        // After consuming, should have less
        limiter.consume(100_000).unwrap();
        let available_after = limiter.available_tokens().unwrap();
        assert_eq!(available_after, 1_150_000);
    }

    #[test]
    fn test_multiple_consumes() {
        let limiter = BandwidthLimiter::new(10);
        
        // Multiple small consumes should work
        limiter.consume(10_000).unwrap();
        limiter.consume(20_000).unwrap();
        limiter.consume(30_000).unwrap();
        
        let available = limiter.available_tokens().unwrap();
        assert_eq!(available, 1_190_000);
    }

    #[test]
    fn test_bandwidth_limit_compliance() {
        let limiter = BandwidthLimiter::new(1); // 1 Mbps = 125,000 bytes/sec
        
        // Transfer 250,000 bytes (2 seconds worth)
        let start = Instant::now();
        limiter.consume(250_000).unwrap();
        let elapsed = start.elapsed();
        
        // Calculate actual transfer rate
        let bytes_per_second = 250_000.0 / elapsed.as_secs_f64();
        let mbps = bytes_per_second / 125_000.0;
        
        // Should be close to 1 Mbps (allow 20% tolerance for timing variations)
        assert!(mbps >= 0.8 && mbps <= 1.2, "Transfer rate {} Mbps is outside acceptable range", mbps);
    }

    #[test]
    fn test_zero_bytes_consume() {
        let limiter = BandwidthLimiter::new(10);
        
        // Consuming 0 bytes should be instant
        let start = Instant::now();
        limiter.consume(0).unwrap();
        let elapsed = start.elapsed();
        
        assert!(elapsed.as_millis() < 10);
    }

    #[test]
    fn test_disabled_limiter_no_blocking() {
        let limiter = BandwidthLimiter::new(0); // Disabled
        
        // Should consume large amount instantly
        let start = Instant::now();
        limiter.consume(10_000_000).unwrap(); // 10 MB
        let elapsed = start.elapsed();
        
        // Should be nearly instant
        assert!(elapsed.as_millis() < 10);
    }
}
