import React, { useState, useEffect } from 'react';
import { useTauri } from '../../hooks/useTauri';
import { Tag, X } from 'lucide-react';

interface ActivityFilterProps {
  selectedActivities: string[];
  onSelectionChange: (activities: string[]) => void;
  onApplyFilter: (activities: string[]) => void;
}

interface ActivityCount {
  activity_name: string;
  count: number;
}

export const ActivityFilter: React.FC<ActivityFilterProps> = ({
  selectedActivities,
  onSelectionChange,
  onApplyFilter,
}) => {
  const [showPanel, setShowPanel] = useState(false);
  const [activityCounts, setActivityCounts] = useState<ActivityCount[]>([]);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const { getActivityCounts } = useTauri();

  useEffect(() => {
    if (showPanel) {
      loadActivityCounts();
    }
  }, [showPanel]);

  const loadActivityCounts = async () => {
    try {
      setLoading(true);
      const counts = await getActivityCounts() as [string, number][];
      // Convert tuple array to ActivityCount objects
      const activityCounts = counts.map(([activity_name, count]) => ({
        activity_name,
        count,
      }));
      setActivityCounts(activityCounts);
      setError(null);
    } catch (err) {
      setError('Failed to load activity counts');
      console.error('Failed to load activity counts:', err);
      // For now, show empty list if command doesn't exist
      setActivityCounts([]);
    } finally {
      setLoading(false);
    }
  };

  const handleActivityToggle = (activityName: string) => {
    const newSelection = selectedActivities.includes(activityName)
      ? selectedActivities.filter(a => a !== activityName)
      : [...selectedActivities, activityName];
    
    onSelectionChange(newSelection);
    onApplyFilter(newSelection);
  };

  const handleClearAll = () => {
    onSelectionChange([]);
    onApplyFilter([]);
  };

  return (
    <div className="relative">
      <button
        onClick={() => setShowPanel(!showPanel)}
        className="p-2 hover:bg-gray-700 rounded-lg transition-colors text-gray-400 hover:text-white relative"
        title="Filter by activity"
        aria-label="Filter by activity"
      >
        <Tag className="w-5 h-5" />
        {selectedActivities.length > 0 && (
          <div className="absolute -top-0.5 -right-0.5 w-4 h-4 bg-white/20 rounded-full flex items-center justify-center">
            <span className="text-[10px] font-bold text-white">{selectedActivities.length}</span>
          </div>
        )}
      </button>

      {showPanel && (
        <>
          {/* Backdrop - click to close */}
          <div 
            className="fixed inset-0 z-40"
            onClick={() => setShowPanel(false)}
          />
          
          <div className="absolute top-full left-0 mt-2 bg-gray-800/95 backdrop-blur-sm border border-gray-700 rounded-lg shadow-xl p-5 z-50 w-80">
            <div className="flex items-center justify-between mb-3">
              <h3 className="text-sm font-semibold text-white">Filter by Activity</h3>
              <button
                onClick={() => setShowPanel(false)}
                className="text-gray-400 hover:text-white transition-colors"
              >
                <X className="w-4 h-4" />
              </button>
            </div>

          {error && (
            <div className="mb-3 p-2 bg-red-900/50 border border-red-700 text-red-300 rounded text-xs">
              {error}
            </div>
          )}

          {/* Selected Activities */}
          {selectedActivities.length > 0 && (
            <div className="mb-3">
              <div className="flex items-center justify-between mb-2">
                <label className="text-xs text-gray-400 font-medium">
                  Selected ({selectedActivities.length})
                </label>
                <button
                  onClick={handleClearAll}
                  className="text-xs text-red-400 hover:text-red-300"
                >
                  Clear All
                </button>
              </div>
              <div className="flex flex-wrap gap-1.5">
                {selectedActivities.map((activity) => (
                  <span
                    key={activity}
                    className="inline-flex items-center px-2 py-1 bg-white/10 text-white text-xs rounded capitalize"
                  >
                    {activity}
                    <button
                      onClick={() => handleActivityToggle(activity)}
                      className="ml-1 text-gray-400 hover:text-white"
                    >
                      ×
                    </button>
                  </span>
                ))}
              </div>
            </div>
          )}

          {/* Activity List */}
          <div>
            <label className="text-xs text-gray-400 mb-2 block font-medium">
              Available Activities
            </label>
            {loading ? (
              <div className="flex items-center justify-center py-8">
                <div className="animate-spin rounded-full h-6 w-6 border-b-2 border-white"></div>
              </div>
            ) : activityCounts.length === 0 ? (
              <div className="text-xs text-gray-500 py-8 text-center">
                No activities found. Tag some photos with activities first.
              </div>
            ) : (
              <div className="max-h-64 overflow-y-auto space-y-1">
                {activityCounts.map(({ activity_name, count }) => (
                  <label
                    key={activity_name}
                    className="flex items-center justify-between p-2 hover:bg-gray-700/50 rounded cursor-pointer"
                  >
                    <div className="flex items-center space-x-2">
                      <input
                        type="checkbox"
                        checked={selectedActivities.includes(activity_name)}
                        onChange={() => handleActivityToggle(activity_name)}
                        className="rounded border-gray-600 bg-gray-700 text-white focus:ring-white/30"
                      />
                      <span className="text-sm text-white capitalize">
                        {activity_name}
                      </span>
                    </div>
                    <span className="text-xs text-gray-400">
                      {count.toLocaleString()}
                    </span>
                  </label>
                ))}
              </div>
            )}
          </div>
        </div>
        </>
      )}
    </div>
  );
};
