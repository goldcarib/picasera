import React, { useState, useMemo } from 'react';
import { MapPin, X } from 'lucide-react';
import { Photo } from '../../types';

interface LocationFilterProps {
  selectedCountry: string | null;
  onCountrySelect: (countryCode: string | null) => void;
  photos: Photo[];
}

export const LocationFilter: React.FC<LocationFilterProps> = ({
  selectedCountry,
  onCountrySelect,
  photos,
}) => {
  const [showDropdown, setShowDropdown] = useState(false);
  const [searchTerm, setSearchTerm] = useState('');

  // Calculate country statistics from photos
  const countryStats = useMemo(() => {
    const stats = new Map<string, { name: string; count: number }>();
    
    photos.forEach(photo => {
      if (photo.country && photo.country_name) {
        const existing = stats.get(photo.country);
        if (existing) {
          existing.count++;
        } else {
          stats.set(photo.country, { name: photo.country_name, count: 1 });
        }
      }
    });

    // Convert to array and sort by count (descending), then by name
    return Array.from(stats.entries())
      .map(([code, { name, count }]) => ({ code, name, count }))
      .sort((a, b) => b.count - a.count || a.name.localeCompare(b.name));
  }, [photos]);

  // Filter countries by search term
  const filteredCountries = useMemo(() => {
    if (!searchTerm) return countryStats;
    const term = searchTerm.toLowerCase();
    return countryStats.filter(
      country => 
        country.name.toLowerCase().includes(term) ||
        country.code.toLowerCase().includes(term)
    );
  }, [countryStats, searchTerm]);

  const selectedCountryName = countryStats.find(c => c.code === selectedCountry)?.name;

  const handleSelect = (code: string) => {
    onCountrySelect(code);
    setShowDropdown(false);
    setSearchTerm('');
  };

  const handleClear = () => {
    onCountrySelect(null);
    setShowDropdown(false);
    setSearchTerm('');
  };

  if (countryStats.length === 0) {
    return null; // No countries available
  }

  return (
    <div className="relative">
      <button
        onClick={() => setShowDropdown(!showDropdown)}
        className="p-2 hover:bg-gray-700 rounded-lg transition-colors text-gray-400 hover:text-white relative"
        title={selectedCountry ? `Location: ${selectedCountryName}` : "Filter by location"}
        aria-label="Filter by location"
      >
        <MapPin className="w-5 h-5" />
        {selectedCountry && (
          <div
            className="absolute -top-0.5 -right-0.5 w-3 h-3 rounded-full bg-white border-2 border-gray-800"
          />
        )}
      </button>

      {showDropdown && (
        <div className="absolute top-full left-0 mt-2 bg-gray-800/95 backdrop-blur-sm border border-gray-700 rounded-lg shadow-xl z-50 min-w-[280px] max-w-[320px]">
          <div className="p-4">
            <div className="flex items-center justify-between mb-3">
              <h3 className="text-sm font-semibold text-white">Filter by Location</h3>
              <button
                onClick={() => setShowDropdown(false)}
                className="text-gray-400 hover:text-white transition-colors"
              >
                <X className="w-4 h-4" />
              </button>
            </div>

            {/* Search input */}
            <input
              type="text"
              value={searchTerm}
              onChange={(e) => setSearchTerm(e.target.value)}
              placeholder="Search countries..."
              className="w-full px-3 py-2 bg-gray-700 border border-gray-600 rounded-lg text-white text-sm placeholder-gray-400 focus:outline-none focus:border-white/30 mb-3"
            />

            {/* Country list */}
            <div className="max-h-64 overflow-y-auto space-y-1">
              {filteredCountries.length > 0 ? (
                filteredCountries.map((country) => (
                  <button
                    key={country.code}
                    onClick={() => handleSelect(country.code)}
                    className={`w-full flex items-center justify-between px-3 py-2 rounded-lg text-sm transition-colors ${
                      selectedCountry === country.code
                        ? 'bg-white/10 text-white'
                        : 'text-gray-300 hover:bg-gray-700'
                    }`}
                  >
                    <span className="flex items-center gap-2">
                      <MapPin className="w-3 h-3" />
                      {country.name}
                    </span>
                    <span className="text-gray-400 text-xs">
                      {country.count}
                    </span>
                  </button>
                ))
              ) : (
                <div className="text-center py-4 text-gray-400 text-sm">
                  No countries found
                </div>
              )}
            </div>

            {/* Clear button */}
            {selectedCountry && (
              <button
                onClick={handleClear}
                className="w-full mt-3 flex items-center justify-center gap-2 px-3 py-2 bg-gray-700 hover:bg-gray-600 text-white rounded-lg text-sm transition-colors"
              >
                <X className="w-4 h-4" />
                Clear location filter
              </button>
            )}

            {/* Empty state message */}
            {countryStats.length === 0 && (
              <div className="text-center py-4 text-gray-400 text-sm">
                No photos with GPS data found.
                <br />
                Extract location data in Settings.
              </div>
            )}
          </div>
        </div>
      )}
    </div>
  );
};
