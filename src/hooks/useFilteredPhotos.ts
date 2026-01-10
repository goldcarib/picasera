import { useMemo } from 'react';
import { Photo, RgbColor, RatingFilterOption } from '../types';

/**
 * Calculate Euclidean distance between two RGB colors
 */
const colorDistance = (c1: RgbColor, c2: RgbColor): number => {
  const dr = c1.r - c2.r;
  const dg = c1.g - c2.g;
  const db = c1.b - c2.b;
  return Math.sqrt(dr * dr + dg * dg + db * db);
};

/**
 * Check if a photo matches a target color within a threshold
 * @param photoColors Array of dominant colors from the photo
 * @param targetColor Target color to match
 * @param threshold Similarity threshold (0-100, where lower is more strict)
 */
const matchesColor = (
  photoColors: RgbColor[] | undefined,
  targetColor: RgbColor,
  threshold: number
): boolean => {
  if (!photoColors || photoColors.length === 0) {
    return false;
  }

  // Convert threshold (0-100) to distance (0-441)
  // Scale to reasonable range: 100% threshold = 150 max distance
  const maxDistance = (threshold / 100) * 150;

  // Check if any of the photo's dominant colors match
  return photoColors.some(color => colorDistance(color, targetColor) <= maxDistance);
};

export const useFilteredPhotos = (
  photos: Photo[],
  yearFilter: number | null,
  monthFilter: number | null,
  colorFilter: RgbColor | null = null,
  colorThreshold: number = 70,
  countryFilter: string | null = null,
  personFilter: string[] = [],
  facesByPhoto: Map<string, string[]> = new Map(),
  objectFilter: string[] = [],
  objectsByPhoto: Map<string, string[]> = new Map(),
  activityFilter: string[] = [],
  activitiesByPhoto: Map<string, string[]> = new Map(),
  aspectRatioFilter: 'portrait' | 'landscape' | 'square' | null = null,
  ratingFilter: RatingFilterOption | null = null
): Photo[] => {
  return useMemo(() => {
    const startTime = performance.now();
    
    // Debug logging for color filter (only if color filter is active)
    if (colorFilter && import.meta.env.DEV) {
      const photosWithColors = photos.filter(p => p.dominant_colors && p.dominant_colors.length > 0);
      const maxDistance = (colorThreshold / 100) * 150;
      
      console.log(`🎨 Color Filter Active:`);
      console.log(`  Target: RGB(${colorFilter.r}, ${colorFilter.g}, ${colorFilter.b})`);
      console.log(`  Threshold: ${colorThreshold}% (max distance: ${maxDistance.toFixed(1)})`);
      console.log(`  Photos with color data: ${photosWithColors.length} / ${photos.length}`);
    }
    
    const filtered = photos.filter(photo => {
      // Filter by year
      if (yearFilter !== null && photo.year !== yearFilter) {
        return false;
      }
      
      // Filter by month
      if (monthFilter !== null && photo.month !== monthFilter) {
        return false;
      }

      // Filter by color
      if (colorFilter !== null) {
        if (!matchesColor(photo.dominant_colors, colorFilter, colorThreshold)) {
          return false;
        }
      }

      // Filter by country
      if (countryFilter !== null && photo.country !== countryFilter) {
        return false;
      }

      // Filter by person
      if (personFilter.length > 0) {
        const photoPersonIds = facesByPhoto.get(photo.path) || [];
        // Photo must have at least one face tagged with any of the selected people
        const hasMatchingPerson = personFilter.some(personId => 
          photoPersonIds.includes(personId)
        );
        if (!hasMatchingPerson) {
          return false;
        }
      }

      // Filter by object
      if (objectFilter.length > 0) {
        const photoObjects = objectsByPhoto.get(photo.path) || [];
        // Photo must have at least one of the selected objects
        const hasMatchingObject = objectFilter.some(objectClass => 
          photoObjects.includes(objectClass)
        );
        if (!hasMatchingObject) {
          return false;
        }
      }

      // Filter by activity
      if (activityFilter.length > 0) {
        const photoActivities = activitiesByPhoto.get(photo.path) || [];
        // Photo must have at least one of the selected activities
        const hasMatchingActivity = activityFilter.some(activityName => 
          photoActivities.includes(activityName)
        );
        if (!hasMatchingActivity) {
          return false;
        }
      }

      // Filter by aspect ratio
      if (aspectRatioFilter !== null && photo.aspect_ratio) {
        if (aspectRatioFilter === 'portrait' && photo.aspect_ratio >= 1) {
          return false; // Portrait is height > width (aspect ratio < 1)
        }
        if (aspectRatioFilter === 'landscape' && photo.aspect_ratio <= 1) {
          return false; // Landscape is width > height (aspect ratio > 1)
        }
        if (aspectRatioFilter === 'square') {
          // Square is roughly 1:1 (within 5% tolerance)
          const tolerance = 0.05;
          if (Math.abs(photo.aspect_ratio - 1) > tolerance) {
            return false;
          }
        }
      }

      // Filter by rating
      if (ratingFilter !== null) {
        const rating = photo.rating || 0;
        switch (ratingFilter) {
          case '5-stars':
            if (rating !== 5) return false;
            break;
          case '4-stars':
            if (rating !== 4) return false;
            break;
          case '3-stars':
            if (rating !== 3) return false;
            break;
          case '2-stars':
            if (rating !== 2) return false;
            break;
          case '1-star':
            if (rating !== 1) return false;
            break;
          case '4-plus':
            if (rating < 4) return false;
            break;
          case '3-plus':
            if (rating < 3) return false;
            break;
          case '2-plus':
            if (rating < 2) return false;
            break;
          case '1-plus':
            if (rating < 1) return false;
            break;
          case 'unrated':
            if (rating !== 0) return false;
            break;
        }
      }
      
      return true;
    });
    
    const endTime = performance.now();
    const filterTime = endTime - startTime;
    
    if (import.meta.env.DEV && filterTime > 50) {
      console.log(`⚠️ [PERF] Filtering took ${filterTime.toFixed(2)}ms for ${photos.length} photos → ${filtered.length} results`);
    }
    
    if (colorFilter && import.meta.env.DEV) {
      console.log(`  ✓ Matches found: ${filtered.length}`);
    }
    
    return filtered;
  }, [photos, yearFilter, monthFilter, colorFilter, colorThreshold, countryFilter, personFilter, facesByPhoto, objectFilter, objectsByPhoto, activityFilter, activitiesByPhoto, aspectRatioFilter, ratingFilter]);
};
