import React, { useMemo, useState, useEffect } from 'react';
import { X, Calendar } from 'lucide-react';
import { Photo, RgbColor } from '../../types';
import { ColorFilter } from './ColorFilter';
import { PersonFilter } from './PersonFilter';
import { ActivityFilter } from './ActivityFilter';
import { AspectRatioFilter } from './AspectRatioFilter';
import { useTauri } from '../../hooks';

interface FilterBarProps {
  photos: Photo[];
  yearFilter: number | null;
  monthFilter: number | null;
  colorFilter: RgbColor | null;
  colorThreshold: number;
  personFilter: string[];
  activityFilter: string[];
  aspectRatioFilter: 'portrait' | 'landscape' | 'square' | null;
  onFilterChange: (year: number | null, month: number | null) => void;
  onColorFilterChange: (color: RgbColor | null, threshold: number) => void;
  onPersonFilterChange: (personIds: string[]) => void;
  onActivityFilterChange: (activityNames: string[]) => void;
  onAspectRatioFilterChange: (aspectRatio: 'portrait' | 'landscape' | 'square' | null) => void;
}

const MONTH_NAMES = [
  'January', 'February', 'March', 'April', 'May', 'June',
  'July', 'August', 'September', 'October', 'November', 'December'
];

export const FilterBar: React.FC<FilterBarProps> = ({
  photos,
  yearFilter,
  monthFilter,
  colorFilter,
  colorThreshold,
  personFilter,
  activityFilter,
  aspectRatioFilter,
  onFilterChange,
  onColorFilterChange,
  onPersonFilterChange,
  onActivityFilterChange,
  onAspectRatioFilterChange,
}) => {
  const { getPhotosWithoutColorsCount, startColorExtraction } = useTauri();
  const [hasColorData, setHasColorData] = useState(true);
  
  // Check if photos have color data
  useEffect(() => {
    const checkColorData = async () => {
      try {
        const count = await getPhotosWithoutColorsCount();
        setHasColorData(count === 0);
      } catch (error) {
        console.error('Failed to check color data:', error);
        setHasColorData(true); // Assume true on error
      }
    };
    checkColorData();
  }, [getPhotosWithoutColorsCount, photos.length]);
  
  const handleExtractColors = async () => {
    try {
      await startColorExtraction();
    } catch (error) {
      console.error('Failed to start color extraction:', error);
    }
  };
  
  // Extract unique years from photos
  const availableYears = useMemo(() => {
    const years = new Set<number>();
    photos.forEach(photo => {
      if (photo.year) years.add(photo.year);
    });
    return Array.from(years).sort((a, b) => b - a); // Newest first
  }, [photos]);

  // Extract unique months for selected year
  const availableMonths = useMemo(() => {
    if (!yearFilter) return [];
    const months = new Set<number>();
    photos.forEach(photo => {
      if (photo.year === yearFilter && photo.month) {
        months.add(photo.month);
      }
    });
    return Array.from(months).sort((a, b) => a - b);
  }, [photos, yearFilter]);

  const handleYearChange = (year: string) => {
    const newYear = year ? parseInt(year) : null;
    onFilterChange(newYear, null); // Reset month when year changes
  };

  const handleMonthChange = (month: string) => {
    const newMonth = month ? parseInt(month) : null;
    onFilterChange(yearFilter, newMonth);
  };

  const handleClearFilters = () => {
    onFilterChange(null, null);
    onColorFilterChange(null, 50);
    onPersonFilterChange([]);
    onActivityFilterChange([]);
    onAspectRatioFilterChange(null);
  };

  const hasActiveFilters = yearFilter !== null || monthFilter !== null || colorFilter !== null || personFilter.length > 0 || activityFilter.length > 0 || aspectRatioFilter !== null;

  return (
    <div className="bg-gray-800 border-b border-gray-700 px-4 sm:px-6 py-3">
      <div className="flex items-center gap-2 sm:gap-4 flex-wrap">
        <div className="flex items-center gap-2 text-gray-400">
          <Calendar className="w-5 h-5" />
          <span className="text-sm font-medium hidden sm:inline">Filter by date:</span>
        </div>

        {/* Year selector */}
        <select
          value={yearFilter || ''}
          onChange={(e) => handleYearChange(e.target.value)}
          className="bg-gray-700 text-white px-3 py-1.5 rounded-lg text-sm border border-gray-600 focus:outline-none focus:ring-2 focus:ring-blue-500"
        >
          <option value="">All years</option>
          {availableYears.map(year => (
            <option key={year} value={year}>
              {year}
            </option>
          ))}
        </select>

        {/* Month selector (only show if year is selected) */}
        {yearFilter && (
          <select
            value={monthFilter || ''}
            onChange={(e) => handleMonthChange(e.target.value)}
            className="bg-gray-700 text-white px-3 py-1.5 rounded-lg text-sm border border-gray-600 focus:outline-none focus:ring-2 focus:ring-blue-500"
          >
            <option value="">All months</option>
            {availableMonths.map(month => (
              <option key={month} value={month}>
                {MONTH_NAMES[month - 1]}
              </option>
            ))}
          </select>
        )}

        {/* Color filter */}
        <ColorFilter
          selectedColor={colorFilter}
          threshold={colorThreshold}
          onColorSelect={onColorFilterChange}
          hasColorData={hasColorData}
          onExtractColors={handleExtractColors}
        />

        {/* Person filter */}
        <PersonFilter
          selectedPeople={personFilter}
          onPeopleSelect={onPersonFilterChange}
        />

        {/* Activity filter */}
        <ActivityFilter
          selectedActivities={activityFilter}
          onSelectionChange={onActivityFilterChange}
          onApplyFilter={onActivityFilterChange}
        />

        {/* Aspect ratio filter */}
        <AspectRatioFilter
          selectedRatio={aspectRatioFilter}
          onRatioSelect={onAspectRatioFilterChange}
        />

        {/* Clear filters button */}
        {hasActiveFilters && (
          <button
            onClick={handleClearFilters}
            className="flex items-center gap-1 text-sm text-gray-400 hover:text-white transition-colors"
          >
            <X className="w-4 h-4" />
            Clear filters
          </button>
        )}
      </div>
    </div>
  );
};
