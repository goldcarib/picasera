import React, { useState, useEffect } from 'react';
import { Star } from 'lucide-react';
import { RatingFilterOption, RatingStats } from '../../types';
import { useTauri } from '../../hooks';

interface RatingFilterProps {
  selectedFilter: RatingFilterOption | null;
  onFilterChange: (filter: RatingFilterOption | null) => void;
}

export const RatingFilter: React.FC<RatingFilterProps> = ({
  selectedFilter,
  onFilterChange
}) => {
  const [isOpen, setIsOpen] = useState(false);
  const [stats, setStats] = useState<RatingStats | null>(null);
  const { getRatingStatistics } = useTauri();

  useEffect(() => {
    loadStats();
  }, []);

  const loadStats = async () => {
    try {
      const ratingStats = await getRatingStatistics();
      setStats(ratingStats);
    } catch (error) {
      console.error('Failed to load rating statistics:', error);
    }
  };

  const handleOpen = () => {
    setIsOpen(true);
    // Refresh stats when opening the dropdown
    loadStats();
  };

  const filterOptions: { value: RatingFilterOption; label: string; getCount: (s: RatingStats) => number }[] = [
    { value: '5-stars', label: '5 Stars Only', getCount: (s) => s.five_star },
    { value: '4-stars', label: '4 Stars Only', getCount: (s) => s.four_star },
    { value: '3-stars', label: '3 Stars Only', getCount: (s) => s.three_star },
    { value: '2-stars', label: '2 Stars Only', getCount: (s) => s.two_star },
    { value: '1-star', label: '1 Star Only', getCount: (s) => s.one_star },
    { value: '4-plus', label: '4+ Stars', getCount: (s) => s.four_star + s.five_star },
    { value: '3-plus', label: '3+ Stars', getCount: (s) => s.three_star + s.four_star + s.five_star },
    { value: '2-plus', label: '2+ Stars', getCount: (s) => s.two_star + s.three_star + s.four_star + s.five_star },
    { value: '1-plus', label: '1+ Stars', getCount: (s) => s.one_star + s.two_star + s.three_star + s.four_star + s.five_star },
    { value: 'unrated', label: 'Unrated', getCount: (s) => s.unrated },
  ];

  const handleFilterSelect = (filter: RatingFilterOption) => {
    onFilterChange(filter);
    setIsOpen(false);
  };

  const handleClearFilter = () => {
    onFilterChange(null);
    setIsOpen(false);
  };

  const getStarCount = (option: RatingFilterOption): number => {
    switch (option) {
      case '5-stars': return 5;
      case '4-stars': return 4;
      case '4-plus': return 4;
      case '3-stars': return 3;
      case '3-plus': return 3;
      case '2-stars': return 2;
      case '2-plus': return 2;
      case '1-star': return 1;
      case '1-plus': return 1;
      default: return 0;
    }
  };

  const renderStars = (count: number, plus: boolean = false) => {
    return (
      <div className="flex items-center gap-0.5">
        {Array.from({ length: count }).map((_, i) => (
          <Star key={i} className="w-3 h-3 fill-yellow-400 text-yellow-400" />
        ))}
        {plus && <span className="text-xs ml-0.5">+</span>}
      </div>
    );
  };

  return (
    <div className="relative">
      <button
        onClick={() => isOpen ? setIsOpen(false) : handleOpen()}
        className={`
          p-2 rounded-lg transition-colors relative
          ${selectedFilter
            ? 'bg-gray-700 text-white'
            : 'text-gray-400 hover:bg-gray-700 hover:text-white'
          }
        `}
        title="Filter by rating"
      >
        <Star className="w-4 h-4" />
        {selectedFilter && (
          <span className="absolute -top-1 -right-1 w-2 h-2 bg-blue-500 rounded-full" />
        )}
      </button>

      {isOpen && (
        <>
          {/* Backdrop */}
          <div
            className="fixed inset-0 z-40"
            onClick={() => setIsOpen(false)}
          />

          {/* Dropdown */}
          <div className="absolute top-full left-0 mt-2 w-56 bg-gray-800 border border-white/20 rounded-lg shadow-xl z-50 overflow-hidden">
            {filterOptions.map((option) => {
              const count = stats ? option.getCount(stats) : 0;
              const starCount = getStarCount(option.value);
              const isPlus = option.value.includes('plus');

              return (
                <button
                  key={option.value}
                  onClick={() => handleFilterSelect(option.value)}
                  disabled={count === 0}
                  className={`
                    w-full px-4 py-2.5 text-left
                    flex items-center justify-between
                    transition-colors
                    ${selectedFilter === option.value
                      ? 'bg-white/10 text-white'
                      : count === 0
                      ? 'text-gray-500 cursor-not-allowed'
                      : 'text-gray-300 hover:bg-white/5 cursor-pointer'
                    }
                  `}
                >
                  <div className="flex items-center gap-2">
                    {option.value === 'unrated' ? (
                      <div className="flex items-center gap-1">
                        <Star className="w-3 h-3 text-gray-400" />
                        <span className="text-sm">Unrated</span>
                      </div>
                    ) : (
                      renderStars(starCount, isPlus)
                    )}
                  </div>
                  <span className="text-xs text-gray-400">
                    {count}
                  </span>
                </button>
              );
            })}

            {selectedFilter && (
              <>
                <div className="border-t border-white/10 my-1" />
                <button
                  onClick={handleClearFilter}
                  className="w-full px-4 py-2 text-left text-sm text-gray-400 hover:bg-white/5 hover:text-white transition-colors"
                >
                  Clear filter
                </button>
              </>
            )}
          </div>
        </>
      )}
    </div>
  );
};
