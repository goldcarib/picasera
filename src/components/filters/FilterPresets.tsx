import React from 'react';
import { Calendar, MapPin } from 'lucide-react';

export interface FilterPreset {
  id: string;
  name: string;
  description: string;
  icon: React.ReactNode;
  apply: () => void;
}

interface FilterPresetsProps {
  presets: FilterPreset[];
  onClose?: () => void;
}

/**
 * FilterPresets - Quick access to common filter combinations
 * Provides one-click access to popular filter presets
 */
export const FilterPresets: React.FC<FilterPresetsProps> = ({ presets, onClose }) => {
  return (
    <div className="absolute top-full left-0 mt-2 bg-gray-800/95 backdrop-blur-sm border border-gray-700 rounded-lg shadow-xl z-50 min-w-[280px]">
      <div className="p-3 border-b border-gray-700">
        <h3 className="text-sm font-semibold text-white">Filter Presets</h3>
        <p className="text-xs text-gray-400 mt-0.5">Quick access to common filters</p>
      </div>
      <div className="p-2 space-y-1 max-h-[400px] overflow-y-auto">
        {presets.map((preset) => (
          <button
            key={preset.id}
            onClick={() => {
              preset.apply();
              onClose?.();
            }}
            className="w-full flex items-start gap-3 p-2.5 hover:bg-gray-700 rounded-lg transition-colors text-left"
          >
            <div className="flex-shrink-0 w-8 h-8 bg-white/10 rounded-lg flex items-center justify-center text-white">
              {preset.icon}
            </div>
            <div className="flex-1 min-w-0">
              <div className="text-sm font-medium text-white">{preset.name}</div>
              <div className="text-xs text-gray-400 mt-0.5">{preset.description}</div>
            </div>
          </button>
        ))}
      </div>
    </div>
  );
};

/**
 * Hook to generate default filter presets
 */
export const useFilterPresets = (
  photos: any[],
  setFilters: (year: number | null, month: number | null) => void,
  setColorFilter: (color: { r: number; g: number; b: number } | null) => void,
  setCountryFilter: (country: string | null) => void,
  setAspectRatioFilter: (aspectRatio: 'portrait' | 'landscape' | 'square' | null) => void
): FilterPreset[] => {
  return React.useMemo(() => {
    const currentYear = new Date().getFullYear();
    const currentMonth = new Date().getMonth() + 1;
    const thirtyDaysAgo = Date.now() - 30 * 24 * 60 * 60 * 1000;

    // Get unique countries
    const countries = Array.from(
      new Set(photos.map((p) => p.country_name).filter(Boolean))
    ).slice(0, 5);

    const presets: FilterPreset[] = [
      {
        id: 'recent',
        name: 'Recent Photos',
        description: 'Photos from the last 30 days',
        icon: <Calendar className="w-4 h-4" />,
        apply: () => {
          const recentPhotos = photos.filter((p) => p.date_created * 1000 >= thirtyDaysAgo);
          if (recentPhotos.length > 0) {
            // Get the year/month of the most recent photo
            const mostRecent = recentPhotos.sort((a, b) => b.date_created - a.date_created)[0];
            if (mostRecent.year) {
              setFilters(mostRecent.year, mostRecent.month || null);
            }
          }
        },
      },
      {
        id: 'this-year',
        name: 'This Year',
        description: `All photos from ${currentYear}`,
        icon: <Calendar className="w-4 h-4" />,
        apply: () => {
          setFilters(currentYear, null);
        },
      },
      {
        id: 'this-month',
        name: 'This Month',
        description: `Photos from ${new Date().toLocaleString('default', { month: 'long' })} ${currentYear}`,
        icon: <Calendar className="w-4 h-4" />,
        apply: () => {
          setFilters(currentYear, currentMonth);
        },
      },

    ];

    // Add country presets if available
    countries.forEach((country, index) => {
      if (country) {
        presets.push({
          id: `country-${index}`,
          name: country as string,
          description: `Photos taken in ${country}`,
          icon: <MapPin className="w-4 h-4" />,
          apply: () => {
            const photo = photos.find((p) => p.country_name === country);
            if (photo?.country) {
              setCountryFilter(photo.country);
            }
          },
        });
      }
    });

    return presets;
  }, [photos, setFilters, setColorFilter, setCountryFilter, setAspectRatioFilter]);
};
