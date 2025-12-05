import { Photo } from '../types';

/**
 * Searches photos by filename, date, EXIF metadata, tags, and categories
 */
export const searchPhotos = (photos: Photo[], query: string): Photo[] => {
  if (!query || query.trim() === '') {
    return photos;
  }

  const searchTerm = query.toLowerCase().trim();
  const searchTerms = searchTerm.split(/\s+/); // Split by whitespace for multi-word search

  return photos.filter((photo) => {
    // Extract searchable fields
    const filename = photo.path.split(/[\\/]/).pop()?.toLowerCase() || '';
    const dateStr = photo.date_created ? new Date(photo.date_created * 1000).toLocaleDateString() : '';
    const yearStr = photo.year?.toString() || '';
    const monthStr = photo.month?.toString() || '';
    
    // EXIF fields
    const cameraMake = photo.exif?.camera_make?.toLowerCase() || '';
    const cameraModel = photo.exif?.camera_model?.toLowerCase() || '';
    const iso = photo.exif?.iso?.toString() || '';
    const aperture = photo.exif?.aperture?.toString() || '';
    const shutterSpeed = photo.exif?.shutter_speed || '';
    const focalLength = photo.exif?.focal_length?.toString() || '';

    // Tag fields - search both tag names and categories
    const tagNames = photo.tags?.map(tag => tag.name.toLowerCase()).join(' ') || '';
    const tagCategories = photo.tags?.map(tag => tag.category?.toLowerCase() || '').join(' ') || '';

    // Combine all searchable text
    const searchableText = [
      filename,
      dateStr,
      yearStr,
      monthStr,
      cameraMake,
      cameraModel,
      iso,
      aperture,
      shutterSpeed,
      focalLength,
      tagNames,
      tagCategories,
    ].join(' ').toLowerCase();

    // Check if all search terms are present (AND logic)
    return searchTerms.every(term => searchableText.includes(term));
  });
};

/**
 * Gets search suggestions based on current query
 */
export const getSearchSuggestions = (photos: Photo[], query: string): string[] => {
  if (!query || query.trim() === '') {
    return [];
  }

  const searchTerm = query.toLowerCase().trim();
  const suggestions = new Set<string>();

  photos.forEach((photo) => {
    // Filename suggestions
    const filename = photo.path.split(/[\\/]/).pop() || '';
    if (filename.toLowerCase().includes(searchTerm)) {
      suggestions.add(filename);
    }

    // Camera suggestions
    if (photo.exif?.camera_make && photo.exif.camera_make.toLowerCase().includes(searchTerm)) {
      suggestions.add(photo.exif.camera_make);
    }
    if (photo.exif?.camera_model && photo.exif.camera_model.toLowerCase().includes(searchTerm)) {
      suggestions.add(photo.exif.camera_model);
    }

    // Year suggestions
    if (photo.year && photo.year.toString().includes(searchTerm)) {
      suggestions.add(photo.year.toString());
    }

    // Tag suggestions - search both tag names and categories
    if (photo.tags) {
      photo.tags.forEach(tag => {
        if (tag.name.toLowerCase().includes(searchTerm)) {
          suggestions.add(tag.name);
        }
        if (tag.category && tag.category.toLowerCase().includes(searchTerm)) {
          suggestions.add(tag.category);
        }
      });
    }
  });

  return Array.from(suggestions).slice(0, 5); // Limit to 5 suggestions
};

/**
 * Gets the tags that match the search query for a given photo
 * Used to highlight matched tags in search results
 */
export const getMatchedTags = (photo: Photo, query: string): string[] => {
  if (!query || query.trim() === '' || !photo.tags || photo.tags.length === 0) {
    return [];
  }

  const searchTerm = query.toLowerCase().trim();
  const searchTerms = searchTerm.split(/\s+/);
  const matchedTagIds = new Set<string>();

  photo.tags.forEach(tag => {
    // Check if tag name matches any search term
    const tagNameLower = tag.name.toLowerCase();
    const categoryLower = tag.category?.toLowerCase() || '';
    
    searchTerms.forEach(term => {
      if (tagNameLower.includes(term) || categoryLower.includes(term)) {
        matchedTagIds.add(tag.id);
      }
    });
  });

  return Array.from(matchedTagIds);
};
