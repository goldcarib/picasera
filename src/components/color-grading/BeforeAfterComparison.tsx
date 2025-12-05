import React, { useState, useRef, useEffect } from 'react';

interface BeforeAfterComparisonProps {
  beforeImage: string;
  afterImage: string;
  mode: 'toggle' | 'split' | 'side-by-side';
  onModeChange: (mode: 'toggle' | 'split' | 'side-by-side') => void;
}

export const BeforeAfterComparison: React.FC<BeforeAfterComparisonProps> = ({
  beforeImage,
  afterImage,
  mode,
  onModeChange,
}) => {
  const [showBefore, setShowBefore] = useState(false);
  const [splitPosition, setSplitPosition] = useState(50);
  const [isDragging, setIsDragging] = useState(false);
  const containerRef = useRef<HTMLDivElement>(null);

  const handleMouseDown = () => {
    if (mode === 'split') {
      setIsDragging(true);
    }
  };

  const handleMouseMove = (e: React.MouseEvent<HTMLDivElement>) => {
    if (isDragging && containerRef.current && mode === 'split') {
      const rect = containerRef.current.getBoundingClientRect();
      const x = e.clientX - rect.left;
      const percentage = (x / rect.width) * 100;
      setSplitPosition(Math.max(0, Math.min(100, percentage)));
    }
  };

  const handleMouseUp = () => {
    setIsDragging(false);
  };

  useEffect(() => {
    if (isDragging) {
      document.addEventListener('mouseup', handleMouseUp);
      return () => document.removeEventListener('mouseup', handleMouseUp);
    }
  }, [isDragging]);

  return (
    <div className="relative w-full h-full flex flex-col">
      {/* Mode Selector */}
      <div className="absolute top-4 left-4 z-10 flex gap-2 bg-black/60 backdrop-blur-sm rounded-lg p-1">
        <button
          onClick={() => onModeChange('toggle')}
          className={`px-3 py-1.5 rounded text-xs font-medium transition-colors ${
            mode === 'toggle'
              ? 'bg-white text-black'
              : 'text-white/80 hover:text-white hover:bg-white/10'
          }`}
          title="Toggle between before and after"
        >
          Toggle
        </button>
        <button
          onClick={() => onModeChange('split')}
          className={`px-3 py-1.5 rounded text-xs font-medium transition-colors ${
            mode === 'split'
              ? 'bg-white text-black'
              : 'text-white/80 hover:text-white hover:bg-white/10'
          }`}
          title="Split view with slider"
        >
          Split
        </button>
        <button
          onClick={() => onModeChange('side-by-side')}
          className={`px-3 py-1.5 rounded text-xs font-medium transition-colors ${
            mode === 'side-by-side'
              ? 'bg-white text-black'
              : 'text-white/80 hover:text-white hover:bg-white/10'
          }`}
          title="Side by side comparison"
        >
          Side by Side
        </button>
      </div>

      {/* Image Display */}
      <div className="flex-1 relative" ref={containerRef}>
        {mode === 'toggle' && (
          <div className="relative w-full h-full">
            <img
              src={showBefore ? beforeImage : afterImage}
              alt={showBefore ? 'Before' : 'After'}
              className="w-full h-full object-contain"
            />
            <div className="absolute bottom-4 left-1/2 -translate-x-1/2 z-10">
              <button
                onMouseDown={() => setShowBefore(true)}
                onMouseUp={() => setShowBefore(false)}
                onMouseLeave={() => setShowBefore(false)}
                className="px-4 py-2 bg-black/60 backdrop-blur-sm text-white rounded-lg text-sm font-medium hover:bg-black/70 transition-colors"
              >
                {showBefore ? 'Before' : 'Hold to Show Before'}
              </button>
            </div>
          </div>
        )}

        {mode === 'split' && (
          <div
            className="relative w-full h-full overflow-hidden cursor-ew-resize"
            onMouseMove={handleMouseMove}
          >
            {/* After Image (full) */}
            <img
              src={afterImage}
              alt="After"
              className="absolute inset-0 w-full h-full object-contain"
            />

            {/* Before Image (clipped) */}
            <div
              className="absolute inset-0 overflow-hidden"
              style={{ clipPath: `inset(0 ${100 - splitPosition}% 0 0)` }}
            >
              <img
                src={beforeImage}
                alt="Before"
                className="absolute inset-0 w-full h-full object-contain"
              />
            </div>

            {/* Slider */}
            <div
              className="absolute top-0 bottom-0 w-0.5 bg-white cursor-ew-resize"
              style={{ left: `${splitPosition}%` }}
              onMouseDown={handleMouseDown}
            >
              <div className="absolute top-1/2 left-1/2 -translate-x-1/2 -translate-y-1/2 w-8 h-8 bg-white rounded-full shadow-lg flex items-center justify-center">
                <svg
                  className="w-4 h-4 text-black"
                  fill="none"
                  stroke="currentColor"
                  viewBox="0 0 24 24"
                >
                  <path
                    strokeLinecap="round"
                    strokeLinejoin="round"
                    strokeWidth={2}
                    d="M8 9l4-4 4 4m0 6l-4 4-4-4"
                  />
                </svg>
              </div>
            </div>

            {/* Labels */}
            <div className="absolute top-4 left-4 px-2 py-1 bg-black/60 backdrop-blur-sm text-white text-xs rounded">
              Before
            </div>
            <div className="absolute top-4 right-4 px-2 py-1 bg-black/60 backdrop-blur-sm text-white text-xs rounded">
              After
            </div>
          </div>
        )}

        {mode === 'side-by-side' && (
          <div className="flex w-full h-full gap-2">
            <div className="flex-1 relative">
              <img
                src={beforeImage}
                alt="Before"
                className="w-full h-full object-contain"
              />
              <div className="absolute top-4 left-4 px-2 py-1 bg-black/60 backdrop-blur-sm text-white text-xs rounded">
                Before
              </div>
            </div>
            <div className="flex-1 relative">
              <img
                src={afterImage}
                alt="After"
                className="w-full h-full object-contain"
              />
              <div className="absolute top-4 right-4 px-2 py-1 bg-black/60 backdrop-blur-sm text-white text-xs rounded">
                After
              </div>
            </div>
          </div>
        )}
      </div>
    </div>
  );
};
