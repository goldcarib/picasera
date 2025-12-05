import React, { useState, useEffect } from 'react';
import { MapPin } from 'lucide-react';
import { listen } from '@tauri-apps/api/event';
import { useTauri } from '../../hooks';
import { useAppStore } from '../../stores/appStore';
import { LocationReindexProgress } from '../../types';
import { ToastType } from '../Toast';

interface LocationIndexingSectionProps {
  onToast: (message: string, type: ToastType) => void;
}

export const LocationIndexingSection: React.FC<LocationIndexingSectionProps> = ({ onToast }) => {
  const { reindexLocations, getCountryStatistics } = useTauri();
  const { photos } = useAppStore();
  const [reindexing, setReindexing] = useState(false);
  const [progress, setProgress] = useState<LocationReindexProgress | null>(null);
  const [stats, setStats] = useState<{ withLocation: number; withoutLocation: number } | null>(null);

  useEffect(() => {
    // Load stats in background (can be slow)
    getCountryStatistics().then(result => {
      setStats({
        withLocation: result.photos_with_location,
        withoutLocation: result.photos_without_location,
      });
    }).catch(error => {
      console.error('Failed to load location statistics:', error);
      // Set to null to show loading state
      setStats(null);
    });
  }, [getCountryStatistics]);

  const handleReindexLocations = async () => {
    if (reindexing) return;

    const photosWithoutLocation = stats?.withoutLocation || 0;
    if (photosWithoutLocation === 0) {
      onToast('All photos with GPS data already have location information!', 'info');
      return;
    }

    if (!confirm(`Extract location data from GPS coordinates? This will process photos with GPS data.`)) {
      return;
    }

    try {
      setReindexing(true);
      setProgress({ processed: 0, total: photos.length, updated: 0, errors: 0 });

      const unlisten = await listen<LocationReindexProgress>(
        'location-reindex-progress',
        (event) => {
          setProgress(event.payload);
        }
      );

      const result = await reindexLocations();
      
      unlisten();
      setProgress(null);
      
      setStats({
        withLocation: result.photos_with_location,
        withoutLocation: result.photos_without_location,
      });
      
      onToast(`✓ Location data extracted for ${result.photos_with_location} photos!`, 'success');
    } catch (error) {
      console.error('Failed to reindex locations:', error);
      onToast(`Failed to extract locations: ${error}`, 'error');
    } finally {
      setReindexing(false);
    }
  };

  return (
    <section>
      <h3 className="text-lg font-semibold text-white mb-4 flex items-center gap-2">
        <MapPin className="w-5 h-5" />
        Location Filtering
      </h3>
      <div className="bg-gray-800 rounded-lg p-4 space-y-4">
        <div>
          <p className="text-white font-medium mb-2">Location Data Status</p>
          {stats ? (
            <div className="text-sm text-gray-400 space-y-1">
              <p>✓ {stats.withLocation} photos with location data</p>
              {stats.withoutLocation > 0 && (
                <p>⚠ {stats.withoutLocation} photos without location data</p>
              )}
            </div>
          ) : (
            <div className="text-sm text-gray-400">Loading statistics...</div>
          )}
        </div>

        {stats && stats.withoutLocation > 0 && (
          <div>
            <p className="text-sm text-gray-400 mb-4">
              Extract country information from GPS coordinates in photo EXIF data. Uses offline reverse geocoding.
            </p>
            <button
              onClick={handleReindexLocations}
              disabled={reindexing}
              className="w-full flex items-center justify-center gap-2 bg-white/90 hover:bg-white disabled:bg-white/20 disabled:cursor-not-allowed text-black px-4 py-2 rounded-lg transition-colors font-medium"
            >
              <MapPin className={`w-4 h-4 ${reindexing ? 'animate-pulse' : ''}`} />
              {reindexing ? 'Extracting Locations...' : 'Extract Location Data'}
            </button>

            {progress && (
              <div className="mt-4 space-y-2">
                <div className="flex justify-between text-sm text-gray-400 mb-2">
                  <span>Processing: {progress.processed} / {progress.total}</span>
                  <span>{progress.updated} updated</span>
                </div>
                <div className="w-full bg-gray-700 rounded-full h-2 overflow-hidden">
                  <div
                    className="h-full bg-white/80 transition-all duration-300"
                    style={{ width: `${(progress.processed / progress.total) * 100}%` }}
                  />
                </div>
                {progress.errors > 0 && (
                  <p className="text-xs text-yellow-500">
                    {progress.errors} errors (photos without valid GPS data)
                  </p>
                )}
              </div>
            )}
          </div>
        )}
      </div>
    </section>
  );
};
