import React, { useEffect, useState, useCallback } from 'react';
import { convertFileSrc } from '@tauri-apps/api/core';
import { X, Play, Pause, SkipForward, SkipBack } from 'lucide-react';
import { Photo } from '../../types';

interface SlideshowViewerProps {
  photos: Photo[];
  startIndex: number;
  onClose: () => void;
  interval?: number; // Interval in milliseconds
}

export const SlideshowViewer: React.FC<SlideshowViewerProps> = ({
  photos,
  startIndex,
  onClose,
  interval = 3000, // Default 3 seconds
}) => {
  const [currentIndex, setCurrentIndex] = useState(startIndex);
  const [isPlaying, setIsPlaying] = useState(true);
  const [speed, setSpeed] = useState(interval);

  const currentPhoto = photos[currentIndex];
  const imageUrl = convertFileSrc(currentPhoto.path);
  const filename = currentPhoto.path.split(/[\\/]/).pop() || '';

  const goToNext = useCallback(() => {
    setCurrentIndex((prev) => (prev + 1) % photos.length);
  }, [photos.length]);

  const goToPrevious = useCallback(() => {
    setCurrentIndex((prev) => (prev - 1 + photos.length) % photos.length);
  }, [photos.length]);

  const togglePlayPause = useCallback(() => {
    setIsPlaying((prev) => !prev);
  }, []);

  // Auto-advance slideshow
  useEffect(() => {
    if (!isPlaying) return;

    const timer = setInterval(() => {
      goToNext();
    }, speed);

    return () => clearInterval(timer);
  }, [isPlaying, speed, goToNext]);

  // Keyboard controls
  useEffect(() => {
    const handleKeyDown = (e: KeyboardEvent) => {
      switch (e.key) {
        case 'Escape':
          onClose();
          break;
        case ' ':
        case 'p':
        case 'P':
          e.preventDefault();
          togglePlayPause();
          break;
        case 'ArrowLeft':
          goToPrevious();
          break;
        case 'ArrowRight':
          goToNext();
          break;
      }
    };

    window.addEventListener('keydown', handleKeyDown);
    return () => window.removeEventListener('keydown', handleKeyDown);
  }, [onClose, goToNext, goToPrevious, togglePlayPause]);

  const speedOptions = [
    { label: 'Slow', value: 5000 },
    { label: 'Normal', value: 3000 },
    { label: 'Fast', value: 1500 },
  ];

  return (
    <div className="fixed inset-0 bg-black z-50 flex flex-col">
      {/* Header */}
      <div className="absolute top-0 left-0 right-0 bg-gradient-to-b from-black/80 to-transparent p-4 z-10">
        <div className="flex items-center justify-between text-white">
          <div className="flex-1">
            <h2 className="text-lg font-semibold truncate">{filename}</h2>
            <p className="text-sm text-gray-300">
              {currentIndex + 1} of {photos.length}
            </p>
          </div>
          <button
            onClick={onClose}
            className="p-2 hover:bg-white/10 rounded-lg transition-colors"
            aria-label="Close slideshow"
            title="Close (ESC)"
          >
            <X className="w-6 h-6" />
          </button>
        </div>
      </div>

      {/* Main image */}
      <div className="flex-1 flex items-center justify-center p-4">
        <img
          src={imageUrl}
          alt={filename}
          className="max-w-full max-h-full object-contain transition-opacity duration-500"
          key={currentPhoto.path}
        />
      </div>

      {/* Controls */}
      <div className="absolute bottom-0 left-0 right-0 bg-gradient-to-t from-black/80 to-transparent p-6">
        <div className="flex items-center justify-center gap-4">
          {/* Previous button */}
          <button
            onClick={goToPrevious}
            className="p-3 bg-white/10 hover:bg-white/20 text-white rounded-full transition-colors"
            aria-label="Previous photo"
            title="Previous (←)"
          >
            <SkipBack className="w-6 h-6" />
          </button>

          {/* Play/Pause button */}
          <button
            onClick={togglePlayPause}
            className="p-4 bg-blue-600 hover:bg-blue-700 text-white rounded-full transition-colors"
            aria-label={isPlaying ? 'Pause' : 'Play'}
            title={isPlaying ? 'Pause (Space)' : 'Play (Space)'}
          >
            {isPlaying ? (
              <Pause className="w-8 h-8" />
            ) : (
              <Play className="w-8 h-8 ml-1" />
            )}
          </button>

          {/* Next button */}
          <button
            onClick={goToNext}
            className="p-3 bg-white/10 hover:bg-white/20 text-white rounded-full transition-colors"
            aria-label="Next photo"
            title="Next (→)"
          >
            <SkipForward className="w-6 h-6" />
          </button>
        </div>

        {/* Speed controls */}
        <div className="flex items-center justify-center gap-2 mt-4">
          <span className="text-sm text-gray-400">Speed:</span>
          {speedOptions.map((option) => (
            <button
              key={option.value}
              onClick={() => setSpeed(option.value)}
              className={`px-3 py-1 rounded text-sm transition-colors ${
                speed === option.value
                  ? 'bg-blue-600 text-white'
                  : 'bg-white/10 text-gray-300 hover:bg-white/20'
              }`}
            >
              {option.label}
            </button>
          ))}
        </div>

        {/* Keyboard hints */}
        <div className="text-center text-sm text-gray-400 mt-4">
          <span className="inline-block mx-2">← → Navigate</span>
          <span className="inline-block mx-2">Space/P Play/Pause</span>
          <span className="inline-block mx-2">ESC Close</span>
        </div>
      </div>

      {/* Progress indicator */}
      {isPlaying && (
        <div className="absolute bottom-0 left-0 right-0 h-1 bg-white/20">
          <div
            className="h-full bg-blue-500 transition-all"
            style={{
              width: `${((currentIndex + 1) / photos.length) * 100}%`,
            }}
          />
        </div>
      )}
    </div>
  );
};
