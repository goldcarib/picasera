import { create } from 'zustand';
import { Photo, Album, ViewMode, AppSettings, Tag } from '../types';

interface AppStore {
  // Photo data
  photos: Photo[];
  isInitialScanComplete: boolean;
  setInitialScanComplete: (val: boolean) => void;
  selectedPhoto: Photo | null;
  
  // Albums
  albums: Album[];
  selectedAlbum: string | null;
  expandedAlbumIds: Set<string>; // Track which albums are expanded in tree view
  
  // Filters
  yearFilter: number | null;
  monthFilter: number | null;
  searchQuery: string;
  colorFilter: { r: number; g: number; b: number } | null;
  colorThreshold: number;
  countryFilter: string | null; // ISO country code
  personFilter: string[]; // Array of person IDs
  objectFilter: string[]; // Array of object class names
  activityFilter: string[]; // Array of activity names
  aspectRatioFilter: 'portrait' | 'landscape' | 'square' | null; // Aspect ratio filter
  ratingFilter: '5-stars' | '4-stars' | '3-stars' | '2-stars' | '1-star' | '4-plus' | '3-plus' | '2-plus' | '1-plus' | 'unrated' | null; // Rating filter
  
  // Tags
  selectedTags: string[]; // Array of tag IDs for filtering
  availableTags: Tag[]; // All tags in the system
  
  // UI state
  viewMode: ViewMode;
  loading: boolean;
  error: string | null;
  
  // Settings
  settings: AppSettings;
  
  // Batch operations
  selectedPhotoPaths: Set<string>;
  multiSelectMode: boolean;
  
  // AI Features state
  objectDetectionActive: boolean;
  faceDetectionActive: boolean;
  
  // Color extraction status
  colorExtractionStatus: {
    isRunning: boolean;
    isPaused: boolean;
    completed: number;
    total: number;
    currentPath?: string;
  } | null;
  
  // Actions
  setPhotos: (photos: Photo[]) => void;
  addPhoto: (photo: Photo) => void;
  updatePhotoRating: (photoPath: string, rating: number) => void;
  selectPhoto: (photo: Photo | null) => void;
  addAlbum: (album: Album) => void;
  setAlbums: (albums: Album[]) => void;
  selectAlbum: (albumId: string | null) => void;
  toggleAlbumExpansion: (albumId: string) => void;
  expandAlbum: (albumId: string) => void;
  collapseAlbum: (albumId: string) => void;
  setFilters: (year: number | null, month: number | null) => void;
  setSearchQuery: (query: string) => void;
  setColorFilter: (color: { r: number; g: number; b: number } | null, threshold?: number) => void;
  setCountryFilter: (countryCode: string | null) => void;
  setPersonFilter: (personIds: string[]) => void;
  setObjectFilter: (objectClasses: string[]) => void;
  setActivityFilter: (activityNames: string[]) => void;
  setAspectRatioFilter: (aspectRatio: 'portrait' | 'landscape' | 'square' | null) => void;
  setRatingFilter: (rating: '5-stars' | '4-stars' | '3-stars' | '2-stars' | '1-star' | '4-plus' | '3-plus' | '2-plus' | '1-plus' | 'unrated' | null) => void;
  setSelectedTags: (tags: string[]) => void;
  addTag: (tag: string) => void;
  removeTag: (tag: string) => void;
  loadTags: (tags: Tag[]) => void;
  setViewMode: (mode: ViewMode) => void;
  setLoading: (loading: boolean) => void;
  setError: (error: string | null) => void;
  setSettings: (settings: AppSettings) => void;
  updateSettings: (partial: Partial<AppSettings>) => void;
  togglePhotoSelection: (photoPath: string) => void;
  clearSelection: () => void;
  selectAllPhotos: (photoPaths: string[]) => void;
  setMultiSelectMode: (enabled: boolean) => void;
  setObjectDetectionActive: (active: boolean) => void;
  setFaceDetectionActive: (active: boolean) => void;
  setColorExtractionStatus: (status: {
    isRunning: boolean;
    isPaused: boolean;
    completed: number;
    total: number;
    currentPath?: string;
  } | null) => void;
}

export const useAppStore = create<AppStore>((set) => ({
  // Initial state
  photos: [],
  isInitialScanComplete: false,
  setInitialScanComplete: (val) => set({ isInitialScanComplete: val }),
  selectedPhoto: null,
  albums: [],
  selectedAlbum: null,
  expandedAlbumIds: new Set(),
  yearFilter: null,
  monthFilter: null,
  searchQuery: '',
  colorFilter: null,
  colorThreshold: 70,
  countryFilter: null,
  personFilter: [],
  objectFilter: [],
  activityFilter: [],
  aspectRatioFilter: null,
  ratingFilter: null,
  selectedTags: [],
  availableTags: [],
  viewMode: 'grid',
  loading: false,
  error: null,
  settings: {
    thumbnail_size: 400,
    slideshow_speed: 'normal',
    grid_columns: null,
    theme: 'dark',
    auto_generate_thumbnails: true,
    cache_max_size_mb: 1000,
    gallery_layout: 'grid',
    sidebar_collapsed: false,
  },
  selectedPhotoPaths: new Set(),
  multiSelectMode: false,
  objectDetectionActive: false,
  faceDetectionActive: false,
  colorExtractionStatus: null,
  
  // Actions
  setPhotos: (photos) => set({ photos }),
  addPhoto: (photo) => set((state) => ({ photos: [...state.photos, photo] })),
  updatePhotoRating: (photoPath, rating) => set((state) => {
    console.log(`Updating rating in store for ${photoPath} to ${rating}`);
    const updatedPhotos = state.photos.map(photo =>
      photo.path === photoPath ? { ...photo, rating } : photo
    );
    console.log(`Found ${updatedPhotos.filter(p => p.path === photoPath).length} matching photos`);
    return { photos: updatedPhotos };
  }),
  selectPhoto: (photo) => set({ selectedPhoto: photo }),
  addAlbum: (album) => set((state) => ({ albums: [...state.albums, album] })),
  setAlbums: (albums) => set({ albums }),
  selectAlbum: (albumId) => set({ selectedAlbum: albumId }),
  toggleAlbumExpansion: (albumId) => set((state) => {
    const newExpanded = new Set(state.expandedAlbumIds);
    if (newExpanded.has(albumId)) {
      newExpanded.delete(albumId);
    } else {
      newExpanded.add(albumId);
    }
    return { expandedAlbumIds: newExpanded };
  }),
  expandAlbum: (albumId) => set((state) => {
    const newExpanded = new Set(state.expandedAlbumIds);
    newExpanded.add(albumId);
    return { expandedAlbumIds: newExpanded };
  }),
  collapseAlbum: (albumId) => set((state) => {
    const newExpanded = new Set(state.expandedAlbumIds);
    newExpanded.delete(albumId);
    return { expandedAlbumIds: newExpanded };
  }),
  setFilters: (year, month) => set({ yearFilter: year, monthFilter: month }),
  setSearchQuery: (query) => set({ searchQuery: query }),
  setColorFilter: (color, threshold) => set({ 
    colorFilter: color, 
    colorThreshold: threshold !== undefined ? threshold : 70 
  }),
  setCountryFilter: (countryCode) => set({ countryFilter: countryCode }),
  setPersonFilter: (personIds) => set({ personFilter: personIds }),
  setObjectFilter: (objectClasses) => set({ objectFilter: objectClasses }),
  setActivityFilter: (activityNames) => set({ activityFilter: activityNames }),
  setAspectRatioFilter: (aspectRatio) => set({ aspectRatioFilter: aspectRatio }),
  setRatingFilter: (rating) => set({ ratingFilter: rating }),
  setSelectedTags: (tags) => set({ selectedTags: tags }),
  addTag: (tag) => set((state) => ({ 
    selectedTags: [...state.selectedTags, tag] 
  })),
  removeTag: (tag) => set((state) => ({ 
    selectedTags: state.selectedTags.filter(t => t !== tag) 
  })),
  loadTags: (tags) => set({ availableTags: tags }),
  setViewMode: (mode) => set({ viewMode: mode }),
  setLoading: (loading) => set({ loading }),
  setError: (error) => set({ error }),
  setSettings: (settings) => set({ settings }),
  updateSettings: (partial) => set((state) => ({ 
    settings: { ...state.settings, ...partial } 
  })),
  togglePhotoSelection: (photoPath) => set((state) => {
    const newSelection = new Set(state.selectedPhotoPaths);
    if (newSelection.has(photoPath)) {
      newSelection.delete(photoPath);
    } else {
      newSelection.add(photoPath);
    }
    return { selectedPhotoPaths: newSelection };
  }),
  clearSelection: () => set({ selectedPhotoPaths: new Set(), multiSelectMode: false }),
  selectAllPhotos: (photoPaths) => set({ selectedPhotoPaths: new Set(photoPaths) }),
  setMultiSelectMode: (enabled) => set({ 
    multiSelectMode: enabled,
    selectedPhotoPaths: enabled ? new Set() : new Set()
  }),
  setObjectDetectionActive: (active) => set({ objectDetectionActive: active }),
  setFaceDetectionActive: (active) => set({ faceDetectionActive: active }),
  setColorExtractionStatus: (status) => set({ colorExtractionStatus: status }),
}));
