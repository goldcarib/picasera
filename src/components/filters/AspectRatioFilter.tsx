import React, { useState, useRef, useEffect } from 'react';
import { RectangleHorizontal, RectangleVertical, Square } from 'lucide-react';

interface AspectRatioFilterProps {
  selectedRatio: 'portrait' | 'landscape' | 'square' | null;
  onRatioSelect: (aspectRatio: 'portrait' | 'landscape' | 'square' | null) => void;
}

export const AspectRatioFilter: React.FC<AspectRatioFilterProps> = ({ selectedRatio, onRatioSelect }) => {
  const [isOpen, setIsOpen] = useState(false);
  const dropdownRef = useRef<HTMLDivElement>(null);

  // Close dropdown when clicking outside
  useEffect(() => {
    const handleClickOutside = (event: MouseEvent) => {
      if (dropdownRef.current && !dropdownRef.current.contains(event.target as Node)) {
        setIsOpen(false);
      }
    };

    if (isOpen) {
      document.addEventListener('mousedown', handleClickOutside);
    }

    return () => {
      document.removeEventListener('mousedown', handleClickOutside);
    };
  }, [isOpen]);

  const options = [
    { value: 'landscape' as const, label: 'Landscape', icon: <RectangleHorizontal className="w-4 h-4" /> },
    { value: 'portrait' as const, label: 'Portrait', icon: <RectangleVertical className="w-4 h-4" /> },
    { value: 'square' as const, label: 'Square', icon: <Square className="w-4 h-4" /> },
  ];

  const selectedOption = options.find(opt => opt.value === selectedRatio);

  return (
    <div className="relative" ref={dropdownRef}>
      <button
        onClick={() => setIsOpen(!isOpen)}
        className="p-2 hover:bg-gray-700 rounded-lg transition-colors text-gray-400 hover:text-white relative"
        title="Filter by aspect ratio"
        aria-label="Filter by aspect ratio"
      >
        {selectedOption ? selectedOption.icon : <RectangleHorizontal className="w-5 h-5" />}
        {selectedRatio && (
          <span className="absolute top-1 right-1 w-2 h-2 bg-blue-500 rounded-full"></span>
        )}
      </button>

      {isOpen && (
        <div className="absolute top-full left-0 mt-2 bg-gray-800/95 backdrop-blur-sm border border-gray-700 rounded-lg shadow-xl z-50 min-w-[200px]">
          <div className="p-3 border-b border-gray-700">
            <h3 className="text-sm font-semibold text-white">Aspect Ratio</h3>
          </div>
          <div className="p-2 space-y-1">
            {options.map((option) => (
              <button
                key={option.value}
                onClick={() => {
                  onRatioSelect(selectedRatio === option.value ? null : option.value);
                  setIsOpen(false);
                }}
                className={`w-full flex items-center gap-3 p-2.5 rounded-lg transition-colors text-left ${
                  selectedRatio === option.value
                    ? 'bg-white/20 text-white'
                    : 'hover:bg-gray-700 text-gray-300'
                }`}
              >
                <div className="flex-shrink-0 w-8 h-8 bg-white/10 rounded-lg flex items-center justify-center">
                  {option.icon}
                </div>
                <span className="text-sm font-medium">{option.label}</span>
              </button>
            ))}
            {selectedRatio && (
              <>
                <div className="border-t border-gray-700 my-2"></div>
                <button
                  onClick={() => {
                    onRatioSelect(null);
                    setIsOpen(false);
                  }}
                  className="w-full p-2.5 text-sm text-gray-400 hover:text-white hover:bg-gray-700 rounded-lg transition-colors"
                >
                  Clear Filter
                </button>
              </>
            )}
          </div>
        </div>
      )}
    </div>
  );
};
