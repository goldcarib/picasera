import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { Photo, ThumbnailProgress, ThumbnailResult, CacheStats, AppSettings, LocationStatistics, ObjectDetectionResult, RatingStats, Tag, SystemFolders, ImageData, ImageSize, Priority, CacheStatistics, PreloadStatus, ImageCacheConfig } from '../types';

/**
 * Custom hook for Tauri command invocations with centralized error handling
 */
export const useTauri = () => {
  const handleError = (operation: string, error: unknown) => {
    const errorMessage = error instanceof Error ? error.message : String(error);
    console.error(`${operation} failed:`, errorMessage);
    throw new Error(`${operation} failed: ${errorMessage}`);
  };

  return {
    /**
     * Scans a directory for photos and returns their metadata
     * @deprecated Use startScan for new event-driven scanning
     */
    // REMOVED: scanDirectory has been replaced by startScan for streaming, non-blocking scans
    // Use startScan + event listeners instead of the old blocking scanDirectory
    
    /**
     * Legacy scan method for special cases that need to wait for completion
     * Uses scan_directory_with_albums_command but only returns photos
     * Should be avoided in favor of streaming scan when possible
     */
    scanDirectoryLegacy: async (path: string): Promise<Photo[]> => {
      try {
        const result = await invoke<{photos: Photo[], albums: any[]}>('scan_directory_with_albums_command', { path });
        return result.photos;
      } catch (error) {
        return handleError('Legacy scan directory', error);
      }
    },

    /**
     * Starts streaming scan that returns immediately and emits events
     * Use this instead of scanDirectory for responsive UI
     */
    startScan: async (path: string): Promise<void> => {
      try {
        await invoke('start_scan_command', { path });
      } catch (error) {
        handleError('Start scan', error);
      }
    },

    /**
     * Starts incremental scan that only processes new or modified files
     * Returns immediately and emits events with change statistics
     */
    startIncrementalScan: async (path: string): Promise<void> => {
      try {
        await invoke('start_incremental_scan_command', { path });
      } catch (error) {
        handleError('Start incremental scan', error);
      }
    },

    /**
     * Cancels the currently running scan operation
     */
    cancelScan: async (): Promise<void> => {
      try {
        await invoke('cancel_scan_command');
      } catch (error) {
        handleError('Cancel scan', error);
      }
    },

    /**
     * Gets the status of the current scan operation
     */
    getScanStatus: async (): Promise<boolean> => {
      try {
        const result = await invoke<boolean>('get_scan_status');
        return result;
      } catch (error) {
        return handleError('Get scan status', error);
      }
    },

    /**
     * Gets paths to common system folders (Documents, Pictures, Desktop, Downloads)
     * Returns null for folders that don't exist or can't be accessed
     */
    getSystemFolders: async (): Promise<SystemFolders> => {
      try {
        const result = await invoke<SystemFolders>('get_system_folders_command');
        return result;
      } catch (error) {
        return handleError('Get system folders', error);
      }
    },

    /**
     * Scans multiple directories in parallel and returns combined photo list
     * Deduplicates photos found in multiple paths
     * Emits photo-discovered events for progressive loading
     */
    scanMultipleDirectories: async (paths: string[]): Promise<Photo[]> => {
      try {
        const result = await invoke<Photo[]>('scan_multiple_directories_command', { paths });
        return result;
      } catch (error) {
        return handleError('Scan multiple directories', error);
      }
    },

    /**
     * Scans all accessible drives/volumes on the system
     * Skips system directories and handles permission errors gracefully
     * Emits progress events with current drive/directory being scanned
     */
    scanAllDrives: async (): Promise<Photo[]> => {
      try {
        const result = await invoke<Photo[]>('scan_all_drives_command');
        return result;
      } catch (error) {
        return handleError('Scan all drives', error);
      }
    },

    /**
     * Indexes a single photo file and returns its metadata
     */
    indexSinglePhoto: async (path: string): Promise<Photo> => {
      try {
        const result = await invoke<Photo>('index_single_photo_command', { path });
        return result;
      } catch (error) {
        return handleError('Index single photo', error);
      }
    },

    /**
     * Extracts EXIF data from a photo on-demand
     * Returns null if no EXIF data is available
     */
    extractExif: async (path: string): Promise<any | null> => {
      try {
        const result = await invoke<any | null>('extract_exif_command', { path });
        return result;
      } catch (error) {
        console.warn('EXIF extraction failed for', path, ':', error);
        return null; // Return null instead of throwing for EXIF failures
      }
    },

    /**
     * Deletes a photo file from disk
     */
    deletePhoto: async (path: string): Promise<void> => {
      try {
        await invoke('delete_photo_command', { path });
      } catch (error) {
        handleError('Delete photo', error);
      }
    },

    /**
     * Shows a photo file in the system file explorer
     */
    showInFolder: async (path: string): Promise<void> => {
      try {
        await invoke('show_in_folder_command', { path });
      } catch (error) {
        handleError('Show in folder', error);
      }
    },

    /**
     * Opens the browser's native print dialog for the photo
     * Uses an iframe to load the image and trigger the print dialog
     * Prints at native resolution - no quality loss
     * Auto-detects orientation (portrait/landscape) based on image dimensions
     */
    printPhoto: async (path: string): Promise<void> => {
      try {
        const { convertFileSrc } = await import('@tauri-apps/api/core');
        
        // Convert the file path to a URL that can be loaded in the browser
        const imageUrl = convertFileSrc(path);
        
        // Create a hidden iframe for printing
        const iframe = document.createElement('iframe');
        iframe.style.position = 'fixed';
        iframe.style.right = '0';
        iframe.style.bottom = '0';
        iframe.style.width = '0';
        iframe.style.height = '0';
        iframe.style.border = 'none';
        document.body.appendChild(iframe);
        
        // Pre-load image to detect orientation
        const tempImg = new Image();
        tempImg.src = imageUrl;
        
        tempImg.onload = () => {
          const isPortrait = tempImg.naturalHeight > tempImg.naturalWidth;
          const orientation = isPortrait ? 'portrait' : 'landscape';
          
          // Set up the print document with correct orientation
          const printDocument = `
            <!DOCTYPE html>
            <html>
              <head>
                <title>Print Photo</title>
                <style>
                  @page {
                    margin: 0;
                    size: ${orientation};
                  }
                  * {
                    margin: 0;
                    padding: 0;
                    box-sizing: border-box;
                  }
                  body {
                    margin: 0;
                    padding: 0;
                    display: flex;
                    justify-content: center;
                    align-items: center;
                    min-height: 100vh;
                  }
                  img {
                    max-width: 100%;
                    max-height: 100vh;
                    width: auto;
                    height: auto;
                    display: block;
                    object-fit: contain;
                  }
                  @media print {
                    body {
                      margin: 0;
                      padding: 0;
                    }
                    img {
                      max-width: 100%;
                      max-height: 100%;
                      page-break-inside: avoid;
                    }
                  }
                </style>
              </head>
              <body>
                <img src="${imageUrl}" alt="Photo to print" />
              </body>
            </html>
          `;
          
          // Write the document and trigger print
          const iframeDoc = iframe.contentWindow?.document;
          if (iframeDoc) {
            iframeDoc.open();
            iframeDoc.write(printDocument);
            iframeDoc.close();
            
            // Wait for image to load in iframe, then print
            const img = iframeDoc.querySelector('img');
            if (img) {
              img.onload = () => {
                // Small delay to ensure rendering is complete
                setTimeout(() => {
                  iframe.contentWindow?.print();
                  
                  // Clean up after print dialog closes
                  setTimeout(() => {
                    document.body.removeChild(iframe);
                  }, 1000);
                }, 100);
              };
              
              // If image fails to load in iframe, clean up
              img.onerror = () => {
                document.body.removeChild(iframe);
                throw new Error('Failed to load image for printing');
              };
            }
          }
        };
        
        // If pre-load fails, clean up
        tempImg.onerror = () => {
          document.body.removeChild(iframe);
          throw new Error('Failed to load image for printing');
        };
      } catch (error) {
        handleError('Print photo', error);
      }
    },

    /**
     * Shares a photo using platform-specific sharing
     * Windows 10+: Opens native Windows Share dialog
     * macOS/Linux: Reveals file in explorer for manual sharing
     */
    sharePhoto: async (path: string): Promise<void> => {
      try {
        // Detect Windows
        const isWindows = navigator.userAgent.toLowerCase().includes('win');
        
        if (isWindows) {
          // Use Windows-specific share dialog
          await invoke('share_photo_windows', { path });
        } else {
          // Fallback: reveal in file explorer for macOS/Linux
          const { revealItemInDir } = await import('@tauri-apps/plugin-opener');
          await revealItemInDir(path);
        }
      } catch (error) {
        handleError('Share photo', error);
      }
    },

    /**
     * Loads the cached photo index from disk
     */
    loadIndex: async (): Promise<Photo[]> => {
      try {
        const result = await invoke<Photo[]>('load_index_command');
        return result;
      } catch (error) {
        return handleError('Load index', error);
      }
    },

    /**
     * Saves the photo index to disk
     */
    saveIndex: async (photos: Photo[]): Promise<void> => {
      try {
        await invoke('save_index_command', { photos });
      } catch (error) {
        handleError('Save index', error);
      }
    },

    /**
     * Gets the path to the index file (for debugging)
     */
    getIndexPath: async (): Promise<string> => {
      try {
        const result = await invoke<string>('get_index_path_command');
        return result;
      } catch (error) {
        return handleError('Get index path', error);
      }
    },

    /**
     * Clears all data from the SQLite database (photos, albums, objects)
     * This is a destructive operation that cannot be undone
     */
    clearIndex: async (): Promise<void> => {
      try {
        await invoke('clear_index_command');
      } catch (error) {
        handleError('Clear index', error);
      }
    },

    /**
     * Creates a new album with optional parent
     */
    createAlbum: async (name: string, parentId?: string) => {
      try {
        const result = await invoke('create_album_command', { 
          name, 
          parentId: parentId || null 
        });
        return result;
      } catch (error) {
        return handleError('Create album', error);
      }
    },

    /**
     * Gets all albums
     */
    getAlbums: async () => {
      try {
        const result = await invoke('get_albums_command');
        return result;
      } catch (error) {
        return handleError('Get albums', error);
      }
    },

    /**
     * Adds a photo to an album
     */
    addPhotoToAlbum: async (albumId: string, photoPath: string) => {
      try {
        await invoke('add_photo_to_album_command', { albumId, photoPath });
      } catch (error) {
        handleError('Add photo to album', error);
      }
    },

    /**
     * Removes a photo from an album
     */
    removePhotoFromAlbum: async (albumId: string, photoPath: string) => {
      try {
        await invoke('remove_photo_from_album_command', { albumId, photoPath });
      } catch (error) {
        handleError('Remove photo from album', error);
      }
    },

    /**
     * Renames an album
     */
    renameAlbum: async (albumId: string, newName: string) => {
      try {
        await invoke('rename_album_command', { albumId, newName });
      } catch (error) {
        handleError('Rename album', error);
      }
    },

    /**
     * Deletes an album
     */
    deleteAlbum: async (albumId: string) => {
      try {
        await invoke('delete_album_command', { albumId });
      } catch (error) {
        handleError('Delete album', error);
      }
    },

    /**
     * Gets the cached thumbnail path if it exists (non-blocking, doesn't generate)
     */
    getCachedThumbnail: async (photoPath: string): Promise<string | null> => {
      try {
        const result = await invoke<string | null>('get_cached_thumbnail_command', { photoPath });
        return result;
      } catch (error) {
        return handleError('Get cached thumbnail', error);
      }
    },

    /**
     * Batch check for cached thumbnails (more efficient than individual checks)
     * Returns a map of photo path -> thumbnail path (or null if no thumbnail)
     */
    batchCheckThumbnails: async (photoPaths: string[]): Promise<Record<string, string | null>> => {
      try {
        const result = await invoke<Record<string, string | null>>('batch_check_thumbnails_command', { photoPaths });
        return result;
      } catch (error) {
        return handleError('Batch check thumbnails', error);
      }
    },

    /**
     * Gets or generates a thumbnail for a photo
     */
    getThumbnail: async (photoPath: string): Promise<string> => {
      try {
        const result = await invoke<string>('get_thumbnail_command', { photoPath });
        return result;
      } catch (error) {
        return handleError('Get thumbnail', error);
      }
    },

    /**
     * Gets cache statistics including size and entry count
     */
    getCacheStats: async (): Promise<CacheStats> => {
      try {
        const result = await invoke<CacheStats>('get_cache_stats_command');
        return result;
      } catch (error) {
        return handleError('Get cache stats', error);
      }
    },

    /**
     * Clears the thumbnail cache
     */
    clearCache: async (): Promise<void> => {
      try {
        await invoke('clear_cache_command');
      } catch (error) {
        handleError('Clear cache', error);
      }
    },

    /**
     * Repairs cache metadata by removing orphaned entries
     * @returns Number of entries repaired
     */
    repairCache: async (): Promise<number> => {
      try {
        const result = await invoke<number>('repair_cache_metadata_command');
        return result;
      } catch (error) {
        return handleError('Repair cache', error);
      }
    },

    /**
     * Rotates an image and saves as a new file
     */
    rotateImage: async (photoPath: string, degrees: number): Promise<string> => {
      try {
        const result = await invoke<string>('rotate_image_command', { photoPath, degrees });
        return result;
      } catch (error) {
        return handleError('Rotate image', error);
      }
    },

    /**
     * Crops an image and saves as a new file
     */
    cropImage: async (
      photoPath: string,
      x: number,
      y: number,
      width: number,
      height: number
    ): Promise<string> => {
      try {
        const result = await invoke<string>('crop_image_command', {
          photoPath,
          x,
          y,
          width,
          height,
        });
        return result;
      } catch (error) {
        return handleError('Crop image', error);
      }
    },

    /**
     * Applies filters to an image and saves as a new file
     */
    applyFilters: async (
      photoPath: string,
      brightness: number,
      contrast: number,
      saturation: number
    ): Promise<string> => {
      try {
        const result = await invoke<string>('apply_filters_command', {
          photoPath,
          brightness,
          contrast,
          saturation,
        });
        return result;
      } catch (error) {
        return handleError('Apply filters', error);
      }
    },

    /**
     * Batch generates thumbnails for multiple photos with progress reporting
     * @param photoPaths Array of photo paths to generate thumbnails for
     * @param onProgress Callback function called with progress updates
     * @returns Array of results for each photo
     */
    batchGenerateThumbnails: async (
      photoPaths: string[],
      onProgress?: (progress: ThumbnailProgress) => void
    ): Promise<ThumbnailResult[]> => {
      try {
        // Set up progress listener if callback provided
        let unlisten: (() => void) | undefined;
        if (onProgress) {
          unlisten = await listen<ThumbnailProgress>('thumbnail-progress', (event) => {
            onProgress(event.payload);
          });
        }

        // Invoke the batch generation command
        const results = await invoke<ThumbnailResult[]>('batch_generate_thumbnails_command', {
          photoPaths,
        });

        // Clean up listener
        if (unlisten) {
          unlisten();
        }

        return results;
      } catch (error) {
        return handleError('Batch generate thumbnails', error);
      }
    },

    /**
     * Loads application settings from disk
     */
    loadSettings: async (): Promise<AppSettings> => {
      try {
        const result = await invoke<AppSettings>('load_settings_command');
        return result;
      } catch (error) {
        return handleError('Load settings', error);
      }
    },

    /**
     * Saves application settings to disk
     */
    saveSettings: async (settings: AppSettings): Promise<void> => {
      try {
        await invoke('save_settings_command', { settings });
      } catch (error) {
        handleError('Save settings', error);
      }
    },

    /**
     * Gets the path to the settings file (for debugging)
     */
    getSettingsPath: async (): Promise<string> => {
      try {
        const result = await invoke<string>('get_settings_path_command');
        return result;
      } catch (error) {
        return handleError('Get settings path', error);
      }
    },

    /**
     * Finds duplicate photos using perceptual hashing
     * @param photoPaths Array of photo paths to check
     * @param threshold Similarity threshold (0-64, lower = more similar)
     * @returns Groups of duplicate photo paths
     */
    findDuplicates: async (photoPaths: string[], threshold: number): Promise<string[][]> => {
      try {
        const result = await invoke<string[][]>('find_duplicates_command', {
          photoPaths,
          threshold,
        });
        return result;
      } catch (error) {
        return handleError('Find duplicates', error);
      }
    },

    /**
     * Start background thumbnail generation service
     * @param photoPaths Array of photo paths to generate thumbnails for
     * @param displayOrder Optional array of indices specifying the order to process photos (prioritizes visible photos first)
     */
    startThumbnailService: async (photoPaths: string[], displayOrder?: number[]): Promise<void> => {
      try {
        await invoke('start_thumbnail_service_command', { 
          photoPaths, 
          displayOrder: displayOrder || null 
        });
      } catch (error) {
        handleError('Start thumbnail service', error);
      }
    },

    /**
     * Removes a thumbnail for a specific photo from the cache
     * @param photoPath Path to the photo whose thumbnail should be removed
     * @returns true if a thumbnail was found and removed, false if no thumbnail existed
     */
    removeThumbnail: async (photoPath: string): Promise<boolean> => {
      try {
        const result = await invoke<boolean>('remove_thumbnail_command', { photoPath });
        return result;
      } catch (error) {
        return handleError('Remove thumbnail', error);
      }
    },

    /**
     * Removes thumbnails for multiple photos in a batch operation
     * @param photoPaths Array of photo paths whose thumbnails should be removed
     * @returns Number of thumbnails successfully removed
     */
    batchRemoveThumbnails: async (photoPaths: string[]): Promise<number> => {
      try {
        const result = await invoke<number>('batch_remove_thumbnails_command', { photoPaths });
        return result;
      } catch (error) {
        return handleError('Batch remove thumbnails', error);
      }
    },

    /**
     * Stop the background thumbnail generation service
     */
    stopThumbnailService: async (): Promise<void> => {
      try {
        await invoke('stop_thumbnail_service_command');
      } catch (error) {
        handleError('Stop thumbnail service', error);
      }
    },

    /**
     * Check if the thumbnail service is currently running
     * @returns true if the service is running, false otherwise
     */
    isThumbnailServiceRunning: async (): Promise<boolean> => {
      try {
        const result = await invoke<boolean>('is_thumbnail_service_running_command');
        return result;
      } catch (error) {
        return handleError('Check thumbnail service status', error);
      }
    },

    /**
     * Detect photos that are missing thumbnails
     * This is used for resume capability - on app restart, we can detect
     * which photos still need thumbnails and resume processing
     * @param photoPaths Array of all photo paths to check
     * @returns Array of photo paths that don't have cached thumbnails
     */
    detectMissingThumbnails: async (photoPaths: string[]): Promise<string[]> => {
      try {
        const result = await invoke<string[]>('detect_missing_thumbnails_command', { photoPaths });
        return result;
      } catch (error) {
        return handleError('Detect missing thumbnails', error);
      }
    },

    /**
     * Extract dominant colors from a single photo
     * @param path Path to the photo
     * @returns Array of RGB colors
     */
    extractPhotoColors: async (path: string) => {
      try {
        const result = await invoke('extract_photo_colors', { path });
        return result;
      } catch (error) {
        return handleError('Extract photo colors', error);
      }
    },

    /**
     * Re-index all photos to extract color data for those missing it
     * Emits progress events that can be listened to
     * @returns Number of photos updated with color data
     */
    reindexColors: async (): Promise<number> => {
      try {
        const result = await invoke<number>('reindex_colors');
        return result;
      } catch (error) {
        return handleError('Reindex colors', error);
      }
    },

    /**
     * Starts background color extraction for photos without color data
     * Emits 'color-extraction-progress' and 'color-extraction-complete' events
     */
    startColorExtraction: async (): Promise<void> => {
      try {
        await invoke('start_color_extraction');
      } catch (error) {
        handleError('Start color extraction', error);
      }
    },

    /**
     * Pauses the background color extraction process
     */
    pauseColorExtraction: async (): Promise<void> => {
      try {
        await invoke('pause_color_extraction');
      } catch (error) {
        handleError('Pause color extraction', error);
      }
    },

    /**
     * Resumes the background color extraction process
     */
    resumeColorExtraction: async (): Promise<void> => {
      try {
        await invoke('resume_color_extraction');
      } catch (error) {
        handleError('Resume color extraction', error);
      }
    },

    /**
     * Stops the background color extraction process
     */
    stopColorExtraction: async (): Promise<void> => {
      try {
        await invoke('stop_color_extraction');
      } catch (error) {
        handleError('Stop color extraction', error);
      }
    },

    /**
     * Gets the current status of the background color extraction process
     * @returns Status object with is_running, is_paused, completed, total, and current_path
     */
    getColorExtractionStatus: async (): Promise<{
      is_running: boolean;
      is_paused: boolean;
      completed: number;
      total: number;
      current_path: string | null;
    }> => {
      try {
        const result = await invoke<{
          is_running: boolean;
          is_paused: boolean;
          completed: number;
          total: number;
          current_path: string | null;
        }>('get_color_extraction_status');
        return result;
      } catch (error) {
        return handleError('Get color extraction status', error);
      }
    },

    /**
     * Gets the count of photos without color data
     * @returns Number of photos missing color data
     */
    getPhotosWithoutColorsCount: async (): Promise<number> => {
      try {
        const result = await invoke<number>('get_photos_without_colors_count');
        return result;
      } catch (error) {
        return handleError('Get photos without colors count', error);
      }
    },

    /**
     * Clears all color data and triggers re-extraction
     * @returns Number of color entries cleared
     */
    clearAllColorsAndReextract: async (): Promise<number> => {
      try {
        const result = await invoke<number>('clear_all_colors_and_reextract');
        return result;
      } catch (error) {
        return handleError('Clear all colors and re-extract', error);
      }
    },

    /**
     * Re-index all photos to extract location data from GPS coordinates
     * Emits 'location-reindex-progress' events during processing
     * @returns Location statistics after re-indexing
     */
    reindexLocations: async (): Promise<LocationStatistics> => {
      try {
        const result = await invoke<LocationStatistics>('reindex_locations');
        return result;
      } catch (error) {
        return handleError('Reindex locations', error);
      }
    },

    /**
     * Get statistics about countries in the photo library
     * @returns Location statistics including country counts
     */
    getCountryStatistics: async (): Promise<LocationStatistics> => {
      try {
        const result = await invoke<LocationStatistics>('get_country_statistics');
        return result;
      } catch (error) {
        return handleError('Get country statistics', error);
      }
    },

    /**
     * Get color statistics for the entire library
     * @param photos Array of photos to analyze
     * @returns Array of colors with their frequency counts
     */
    getColorStatistics: async (photos: Photo[]) => {
      try {
        const result = await invoke('get_color_statistics', { photos });
        return result;
      } catch (error) {
        return handleError('Get color statistics', error);
      }
    },

    /**
     * Debug: Log color information for photos
     * This is a client-side helper to inspect color data
     */
    debugPhotoColors: (photos: Photo[], limit: number = 10) => {
      console.log(`\n🎨 Color Data Debug (showing first ${limit} photos):\n`);
      
      const photosWithColors = photos.filter(p => p.dominant_colors && p.dominant_colors.length > 0);
      console.log(`Total photos: ${photos.length}`);
      console.log(`Photos with colors: ${photosWithColors.length}`);
      console.log(`Photos without colors: ${photos.length - photosWithColors.length}\n`);
      
      photosWithColors.slice(0, limit).forEach((photo, i) => {
        const filename = photo.path.split(/[\\/]/).pop();
        console.log(`${i + 1}. ${filename}`);
        console.log(`   Colors:`, photo.dominant_colors?.map(c => 
          `RGB(${c.r},${c.g},${c.b})`
        ).join(', '));
      });
      
      if (photosWithColors.length === 0) {
        console.log('⚠️  No photos have color data! Run color extraction in Settings first.');
      }
    },

    // REMOVED: Face Detection Commands (unused AI features)
    // All face detection, tagging, and similarity commands have been removed
    // to reduce application size and complexity.

    // REMOVED: Object Detection Methods (unused AI features)
    // All object detection commands have been removed to reduce application size.

    // REMOVED: Object detection batch commands (unused AI features)
    // pauseObjectDetectionBatch: async (): Promise<void> => { ... },
    // resumeObjectDetectionBatch: async (): Promise<void> => { ... },
    // stopObjectDetectionBatch: async (): Promise<void> => { ... },

    // REMOVED: Object detection and activity methods (unused AI features)
    // filterPhotosByObjects: async (objectClasses: string[]): Promise<string[]> => { ... },
    // getObjectClassCounts: async (): Promise<[string, number][]> => { ... },
    // addManualTag: async (...): Promise<void> => { ... },
    // removeObjectTag: async (detectionId: string): Promise<void> => { ... },
    // getSemanticGroups: async (): Promise<string[]> => { ... },
    // getSemanticGroupClasses: async (groupName: string): Promise<string[]> => { ... },
    // searchObjectsSemantic: async (query: string): Promise<string[]> => { ... },
    // suggestActivitiesForPhoto: async (photoPath: string) => { ... },
    // getActivityTagsForPhoto: async (photoPath: string) => { ... },
    // addActivityTag: async (...): Promise<void> => { ... },
    // removeActivityTag: async (...): Promise<void> => { ... },
    // rejectActivitySuggestion: async (...): Promise<void> => { ... },
    // getActivityCounts: async (): Promise<[string, number][]> => { ... },

    // REMOVED: Model Download Commands (unused AI features)
    // downloadYoloModelCommand: async (): Promise<string> => { ... },
    // downloadFaceModelCommand: async (): Promise<string> => { ... },
    // checkModelStatus: async (): Promise<{...}> => { ... },
    // cleanupPartialModelDownloads: async (): Promise<void> => { ... },
    // verifyModelIntegrity: async (modelName: string): Promise<boolean> => { ... },

    // Cloud Backup Commands

    /**
     * Gets the current backup configuration
     * @returns Current backup configuration
     */
    getBackupConfig: async () => {
      try {
        const result = await invoke('get_backup_config');
        return result;
      } catch (error) {
        return handleError('Get backup config', error);
      }
    },

    /**
     * Sets the backup configuration
     * @param config New backup configuration
     */
    setBackupConfig: async (config: any): Promise<void> => {
      try {
        await invoke('set_backup_config', { config });
      } catch (error) {
        handleError('Set backup config', error);
      }
    },

    /**
     * Starts a backup operation
     */
    startBackup: async (): Promise<void> => {
      try {
        await invoke('start_backup');
      } catch (error) {
        handleError('Start backup', error);
      }
    },

    /**
     * Pauses the current backup operation
     */
    pauseBackup: async (): Promise<void> => {
      try {
        await invoke('pause_backup');
      } catch (error) {
        handleError('Pause backup', error);
      }
    },

    /**
     * Resumes a paused backup operation
     */
    resumeBackup: async (): Promise<void> => {
      try {
        await invoke('resume_backup');
      } catch (error) {
        handleError('Resume backup', error);
      }
    },

    /**
     * Stops the current backup operation
     */
    stopBackup: async (): Promise<void> => {
      try {
        await invoke('stop_backup');
      } catch (error) {
        handleError('Stop backup', error);
      }
    },

    /**
     * Gets the current backup status
     * @returns Backup status information
     */
    getBackupStatus: async () => {
      try {
        const result = await invoke('get_backup_status');
        return result;
      } catch (error) {
        return handleError('Get backup status', error);
      }
    },

    /**
     * Sets the rating for a single photo
     * @param photoPath Path to the photo
     * @param rating Rating value (0-5, where 0 = unrated)
     */
    setPhotoRating: async (photoPath: string, rating: number): Promise<void> => {
      try {
        await invoke('set_photo_rating', { photoPath, rating });
      } catch (error) {
        return handleError('Set photo rating', error);
      }
    },

    /**
     * Sets the rating for multiple photos
     * @param photoPaths Array of photo paths
     * @param rating Rating value (0-5, where 0 = unrated)
     * @returns Number of photos successfully updated
     */
    batchSetRating: async (photoPaths: string[], rating: number): Promise<number> => {
      try {
        const result = await invoke<number>('batch_set_rating', { photoPaths, rating });
        return result;
      } catch (error) {
        return handleError('Batch set rating', error);
      }
    },

    /**
     * Gets rating statistics for all photos
     * @returns Rating statistics
     */
    getRatingStatistics: async (): Promise<RatingStats> => {
      try {
        const result = await invoke<RatingStats>('get_rating_statistics');
        return result;
      } catch (error) {
        return handleError('Get rating statistics', error);
      }
    },

    /**
     * Manually adds the rating column to the photos table if it doesn't exist.
     * This is a one-time migration helper for existing databases.
     */
    addRatingColumnManually: async (): Promise<string> => {
      try {
        return await invoke<string>('add_rating_column_manually');
      } catch (error) {
        return handleError('Add rating column manually', error);
      }
    },

    /**
     * Saves tags for a photo (replaces existing tags)
     * @param photoPath Path to the photo
     * @param tags Array of tag names
     * @param categories Map of tag names to categories
     */
    savePhotoTags: async (
      photoPath: string,
      tags: string[],
      categories: Record<string, string>
    ): Promise<void> => {
      console.log('🔧 useTauri.savePhotoTags called:', { photoPath, tags, categories });
      try {
        console.log('📡 Invoking Tauri command: save_photo_tags_command');
        await invoke('save_photo_tags_command', { photoPath, tags, categories });
        console.log('✅ Tauri command completed successfully');
      } catch (error) {
        console.error('❌ Tauri command failed:', error);
        return handleError('Save photo tags', error);
      }
    },

    /**
     * Gets all tags for a photo
     * @param photoPath Path to the photo
     * @returns Array of tags
     */
    getPhotoTags: async (photoPath: string): Promise<Tag[]> => {
      console.log('🔧 useTauri.getPhotoTags called:', { photoPath });
      try {
        console.log('📡 Invoking Tauri command: get_photo_tags_command');
        const result = await invoke<Tag[]>('get_photo_tags_command', { photoPath });
        console.log('✅ Retrieved tags:', result);
        return result;
      } catch (error) {
        console.error('❌ Get photo tags failed:', error);
        return handleError('Get photo tags', error);
      }
    },

    /**
     * Searches for tags by name (for autocomplete)
     * @param query Search query
     * @returns Array of matching tags (up to 20)
     */
    searchTags: async (query: string): Promise<Tag[]> => {
      try {
        return await invoke<Tag[]>('search_tags_command', { query });
      } catch (error) {
        return handleError('Search tags', error);
      }
    },

    /**
     * Gets all tags in the database
     * @returns Array of all tags ordered by usage count
     */
    getAllTags: async (): Promise<Tag[]> => {
      try {
        return await invoke<Tag[]>('get_all_tags_command');
      } catch (error) {
        return handleError('Get all tags', error);
      }
    },

    /**
     * Batch saves tags for multiple photos
     * @param photoPaths Array of photo paths
     * @param tagsToAdd Array of tag names to add
     * @param tagsToRemove Array of tag names to remove
     * @param categories Map of tag names to categories
     * @returns Number of photos successfully updated
     */
    batchSaveTags: async (
      photoPaths: string[],
      tagsToAdd: string[],
      tagsToRemove: string[],
      categories: Record<string, string>
    ): Promise<number> => {
      try {
        return await invoke<number>('batch_save_tags_command', {
          photoPaths,
          tagsToAdd,
          tagsToRemove,
          categories,
        });
      } catch (error) {
        return handleError('Batch save tags', error);
      }
    },

    /**
     * Start watching a directory for file system changes
     */
    startFileWatcher: async (path: string): Promise<void> => {
      try {
        await invoke('start_file_watcher_command', { path });
      } catch (error) {
        handleError('Start file watcher', error);
      }
    },

    /**
     * Stop the file watcher
     */
    stopFileWatcher: async (): Promise<void> => {
      try {
        await invoke('stop_file_watcher_command');
      } catch (error) {
        handleError('Stop file watcher', error);
      }
    },

    /**
     * Check if file watcher is running
     */
    isFileWatcherRunning: async (): Promise<boolean> => {
      try {
        return await invoke<boolean>('is_file_watcher_running_command');
      } catch (error) {
        return handleError('Check file watcher status', error);
      }
    },

    /**
     * Get the currently watched path
     */
    getWatchedPath: async (): Promise<string | null> => {
      try {
        return await invoke<string | null>('get_watched_path_command');
      } catch (error) {
        return handleError('Get watched path', error);
      }
    },

    // Advanced Image Loading Methods

    /**
     * Initialize the advanced image loading system
     * @param config Configuration for the image cache
     */
    initAdvancedImageLoading: async (): Promise<void> => {
      try {
        await invoke('init_advanced_image_loading');
      } catch (error) {
        return handleError('Initialize advanced image loading', error);
      }
    },

    /**
     * Load image with progressive loading (thumbnail → preview → full)
     * @param path Path to the image file
     * @param priority Loading priority
     * @returns Array of progressive image data
     */
    loadImageProgressive: async (path: string, priority: Priority = 'Normal'): Promise<ImageData[]> => {
      try {
        // Convert Priority string to u8 number for Rust command
        const priorityNumber = priority === 'Immediate' ? 3 : 
                              priority === 'High' ? 2 : 
                              priority === 'Normal' ? 1 : 0; // Low
        const result = await invoke<ImageData[]>('load_image_progressive', { path, priority: priorityNumber });
        return result;
      } catch (error) {
        return handleError('Load image progressive', error);
      }
    },

    /**
     * Load image at specific size
     * @param path Path to the image file
     * @param size Desired image size
     * @returns Image data
     */
    loadImageSize: async (path: string, size: ImageSize): Promise<ImageData> => {
      try {
        const result = await invoke<ImageData>('load_image_size', { path, size });
        return result;
      } catch (error) {
        return handleError('Load image size', error);
      }
    },

    /**
     * Preload adjacent images for smooth navigation
     * @param paths Array of image paths to preload
     * @param currentIndex Current image index
     * @param range Number of adjacent images to preload (±N)
     */
    preloadAdjacentImages: async (paths: string[], currentIndex: number, range: number = 2): Promise<void> => {
      try {
        await invoke('preload_adjacent_images', { 
          photoPaths: paths, 
          currentIndex, 
          range 
        });
      } catch (error) {
        return handleError('Preload adjacent images', error);
      }
    },

    /**
     * Cancel all active preload operations
     * @param paths Optional array of specific paths to cancel (empty array cancels all)
     */
    cancelPreloads: async (paths: string[] = []): Promise<void> => {
      try {
        await invoke('cancel_preloads', { paths });
      } catch (error) {
        return handleError('Cancel preloads', error);
      }
    },

    /**
     * Get advanced cache statistics
     * @returns Cache statistics including memory usage, hit rates, etc.
     */
    getAdvancedCacheStatistics: async (): Promise<CacheStatistics> => {
      try {
        const result = await invoke<CacheStatistics>('get_advanced_cache_statistics');
        return result;
      } catch (error) {
        return handleError('Get advanced cache statistics', error);
      }
    },

    /**
     * Get preload status
     * @returns Current preload queue status
     */
    getPreloadStatus: async (): Promise<PreloadStatus> => {
      try {
        const result = await invoke<PreloadStatus>('get_preload_status');
        return result;
      } catch (error) {
        return handleError('Get preload status', error);
      }
    },

    /**
     * Clear advanced image cache
     */
    clearAdvancedCache: async (): Promise<void> => {
      try {
        await invoke('clear_advanced_cache');
      } catch (error) {
        return handleError('Clear advanced cache', error);
      }
    },

    /**
     * Update advanced cache configuration
     * @param config New cache configuration
     */
    updateAdvancedCacheConfig: async (config: ImageCacheConfig): Promise<void> => {
      try {
        await invoke('update_advanced_cache_config', { config });
      } catch (error) {
        return handleError('Update advanced cache config', error);
      }
    },

    /**
     * Check if advanced image loading is available
     * @returns True if the system is initialized and available
     */
    isAdvancedImageLoadingAvailable: async (): Promise<boolean> => {
      // DISABLED: Advanced image loading system permanently disabled due to memory issues
      // The system was consuming 1.6GB+ memory and causing app freezes
      // Always return false to prevent any usage
      return false;
    },

    /**
     * Get default advanced image loading configuration
     * @returns Default configuration values
     */
    getDefaultAdvancedImageConfig: async (): Promise<ImageCacheConfig> => {
      try {
        const result = await invoke<ImageCacheConfig>('get_default_advanced_image_config');
        return result;
      } catch (error) {
        return handleError('Get default advanced image config', error);
      }
    },
  };
};
