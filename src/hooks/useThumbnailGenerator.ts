import { useEffect, useRef } from 'react';
import { useTauri } from './useTauri';
import { Photo } from '../types';

/**
 * Background thumbnail generator that processes photos in small batches
 * to avoid freezing the UI and memory spikes
 */
export const useThumbnailGenerator = (photos: Photo[]) => {
  const { batchGenerateThumbnails, getCachedThumbnail } = useTauri();
  const processingRef = useRef(false);
  // Removed queueRef - not used
  const processedRef = useRef(new Set<string>());

  useEffect(() => {
    if (photos.length === 0 || processingRef.current) return;

    const generateThumbnailsInBackground = async () => {
      processingRef.current = true;

      try {
        // Find photos that need thumbnails
        const photosNeedingThumbnails: string[] = [];
        
        for (const photo of photos) {
          if (processedRef.current.has(photo.path)) continue;
          
          try {
            const cached = await getCachedThumbnail(photo.path);
            if (!cached) {
              photosNeedingThumbnails.push(photo.path);
            }
            processedRef.current.add(photo.path);
          } catch (error) {
            console.error(`Failed to check thumbnail for ${photo.path}:`, error);
          }
        }

        if (photosNeedingThumbnails.length === 0) {
          console.log('All thumbnails are cached');
          processingRef.current = false;
          return;
        }

        console.log(`Found ${photosNeedingThumbnails.length} photos needing thumbnails`);

        // Process in small batches of 20
        const BATCH_SIZE = 20;
        for (let i = 0; i < photosNeedingThumbnails.length; i += BATCH_SIZE) {
          const batch = photosNeedingThumbnails.slice(i, i + BATCH_SIZE);
          
          console.log(`Generating thumbnails ${i + 1}-${Math.min(i + BATCH_SIZE, photosNeedingThumbnails.length)} of ${photosNeedingThumbnails.length}`);
          
          try {
            await batchGenerateThumbnails(batch, (progress) => {
              // Progress callback - could update UI here
              if (progress.completed === progress.total) {
                console.log(`Batch complete: ${progress.completed}/${progress.total}`);
              }
            });
            
            // Small delay between batches to let UI breathe
            await new Promise(resolve => setTimeout(resolve, 100));
          } catch (error) {
            console.error('Batch thumbnail generation failed:', error);
          }
        }

        console.log('Background thumbnail generation complete');
      } catch (error) {
        console.error('Thumbnail generation error:', error);
      } finally {
        processingRef.current = false;
      }
    };

    // Start generation after a short delay to let UI settle
    const timer = setTimeout(() => {
      generateThumbnailsInBackground();
    }, 2000);

    return () => {
      clearTimeout(timer);
    };
  }, [photos, batchGenerateThumbnails, getCachedThumbnail]);
};
