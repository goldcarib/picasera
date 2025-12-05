// Core type definitions for Picasero

import { ThemeName } from '../themes';

export interface Photo {
  path: string;
  date_created: number;
  width: number;
  height: number;
  size: number;
  year?: number;
  month?: number;
  exif?: ExifData;
  is_raw: boolean;
  raw_format?: string; // e.g., "Canon RAW", "Nikon RAW"
  dominant_colors?: RgbColor[]; // Top 3-5 dominant colors
  country?: string; // ISO 3166-1 alpha-2 country code (e.g., "US", "FR")
  country_name?: string; // Full country name (e.g., "United States")
  aspect_ratio: number; // width / height (e.g., 1.5 for 3:2, 1.33 for 4:3)
  rating: number; // 0 = unrated, 1-5 = star rating
  tags?: Tag[]; // Manual tags applied to this photo
}

export interface RgbColor {
  r: number;
  g: number;
  b: number;
}

export interface ExifData {
  camera_make?: string;
  camera_model?: string;
  iso?: string;
  aperture?: string;
  shutter_speed?: string;
  focal_length?: string;
  gps_latitude?: string;
  gps_longitude?: string;
  gps_latitude_ref?: string;  // N or S
  gps_longitude_ref?: string; // E or W
}

export interface Album {
  id: string;
  name: string;
  photo_paths: string[];
  created_at: number;
  parent_id: string | null;      // Parent album ID for hierarchy
  folder_path: string | null;    // Source folder path for folder-based albums
  is_manual: boolean;            // true = manually created, false = from folder
  is_orphaned: boolean;          // true = source folder was deleted
}

export interface ThumbnailProgress {
  completed: number;
  total: number;
  current_path: string;
}

export interface ThumbnailResult {
  path: string;
  success: boolean;
  thumbnail_path?: string;
  error?: string;
}

export interface CacheStats {
  total_size_bytes: number;
  total_size_mb: number;
  thumbnail_count: number;
  cache_dir: string;
}

export interface ScanProgress {
  discovered: number;
  processed: number;
  current_path: string;
}

export interface PhotoDiscovered {
  photo: Photo;
  index: number;
  total: number;
}

export interface ScanResult {
  photos: Photo[];
  albums: Album[];
}

export type ViewMode = 'grid' | 'fullscreen';

export interface AppSettings {
  thumbnail_size: number;
  slideshow_speed: 'slow' | 'normal' | 'fast';
  grid_columns: number | null; // null means auto
  theme: ThemeName;
  auto_generate_thumbnails: boolean;
  cache_max_size_mb: number;
  gallery_layout: 'grid' | 'masonry'; // Gallery layout preference
  sidebar_collapsed: boolean; // Sidebar collapsed state (persisted)
}

export interface LocationStatistics {
  total_photos: number;
  photos_with_location: number;
  photos_without_location: number;
  countries: CountryInfo[];
}

export interface CountryInfo {
  code: string;
  name: string;
  photo_count: number;
}

export interface LocationReindexProgress {
  processed: number;
  total: number;
  updated: number;
  errors: number;
}

// Face Detection Types

export interface BoundingBox {
  x: number;
  y: number;
  width: number;
  height: number;
}

export interface Face {
  id: string;
  photo_path: string;
  bbox: BoundingBox;
  confidence: number;
  embedding: number[];
  person_id?: string;
}

export interface Person {
  id: string;
  name: string;
  face_count: number;
  created_at: number;
}

export interface FaceDatabase {
  faces: Face[];
  people: Person[];
}

export interface FaceDetection {
  photo_path: string;
  faces: Face[];
}

export interface FaceDetectionProgress {
  current_photo: string;
  processed: number;
  total: number;
  percentage: number;
}

export interface FaceDetectionStatus {
  is_running: boolean;
  is_paused: boolean;
  last_processed_index: number;
}

export interface SimilarFace {
  id: string;
  photo_path: string;
  bbox: BoundingBox;
  confidence: number;
  embedding: number[];
  person_id?: string;
  similarity: number;
}

// Object Detection Types

export interface ObjectDetection {
  id: string;
  photo_path: string;
  class_name: string;
  class_id: number;
  bbox: BoundingBox;
  confidence: number;
  is_manual: boolean;
}

export interface ObjectDetectionResult {
  photo_path: string;
  detections: ObjectDetection[];
}

export interface ObjectDatabase {
  detections: ObjectDetection[];
  activity_tags: ActivityTag[];
  rejected_suggestions: RejectedSuggestion[];
}

export interface ActivityTag {
  photo_path: string;
  activity_name: string;
  confidence: number;
  is_manual: boolean;
  created_at: number;
}

export interface RejectedSuggestion {
  photo_path: string;
  activity_name: string;
  rejected_at: number;
}

export interface ActivitySuggestion {
  activity_name: string;
  confidence: number;
  matching_objects: string[];
}

// Rating Types

export interface RatingStats {
  unrated: number;
  one_star: number;
  two_star: number;
  three_star: number;
  four_star: number;
  five_star: number;
  total: number;
}

export type RatingFilterOption = 
  | '5-stars'
  | '4-stars'
  | '3-stars'
  | '2-stars'
  | '1-star'
  | '4-plus'
  | '3-plus'
  | '2-plus'
  | '1-plus'
  | 'unrated';

// Tag Types

export interface Tag {
  id: string;
  name: string;
  category?: string;
  usage_count: number;
  created_at: number;
}

export interface PhotoTag {
  photo_path: string;
  tag_id: string;
  tag_name: string;
  category?: string;
  created_at: number;
}

// Cloud Backup Types

export interface CloudFile {
  path: string;
  size: number;
  modified: number;
  metadata?: string;
}

export interface ProviderConfig {
  provider_type: BackupProviderType;
  enabled: boolean;
  is_primary: boolean;
}

export type BackupProviderType =
  | 'AwsS3'
  | 'GoogleDrive'
  | 'Dropbox'
  | 'Ssh'
  | 'Ftp';

export interface BackupScope {
  folders: string[];
  max_file_size_mb: number;
  compress: boolean;
  compression_level: number;
  exclude_types: string[];
}

export interface EncryptionConfig {
  enabled: boolean;
}

export interface BandwidthConfig {
  limit_mbps: number;
  pause_on_metered: boolean;
}

export interface ScheduleConfig {
  auto_backup: boolean;
  interval_hours: number;
}

export interface BackupConfig {
  provider_type: BackupProviderType;
  providers: ProviderConfig[];
  backup_scope: BackupScope;
  encryption: EncryptionConfig;
  bandwidth: BandwidthConfig;
  schedule: ScheduleConfig;
  max_retries: number;
  max_parallel_uploads: number;
}

// Color grading types
export * from './colorGrading';
