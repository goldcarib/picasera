import React, { useState, useEffect } from 'react';
import { ActivitySuggestion, ActivityTag } from '../../types';
import { useTauri } from '../../hooks/useTauri';
import { 
  Sparkles, 
  Check, 
  X, 
  Tag,
  Clock
} from 'lucide-react';

interface ActivitySuggestionsProps {
  photoPath: string;
  onActivityAdded?: (activity: string) => void;
}

interface SuggestionItemProps {
  suggestion: ActivitySuggestion;
  onAccept: (activityName: string) => void;
  onReject: (activityName: string) => void;
  isProcessing: boolean;
}

const SuggestionItem: React.FC<SuggestionItemProps> = ({ 
  suggestion, 
  onAccept, 
  onReject, 
  isProcessing 
}) => {
  const getConfidenceColor = (confidence: number) => {
    if (confidence >= 0.8) return 'text-green-600 bg-green-100 dark:bg-green-900 dark:text-green-300';
    if (confidence >= 0.6) return 'text-yellow-600 bg-yellow-100 dark:bg-yellow-900 dark:text-yellow-300';
    return 'text-red-600 bg-red-100 dark:bg-red-900 dark:text-red-300';
  };

  return (
    <div className="p-3 border border-gray-200 dark:border-gray-700 rounded-lg hover:bg-gray-50 dark:hover:bg-gray-700 transition-colors">
      <div className="flex items-start justify-between">
        <div className="flex-1">
          <div className="flex items-center space-x-2 mb-2">
            <Sparkles className="w-4 h-4 text-blue-500" />
            <h4 className="font-medium text-gray-900 dark:text-white capitalize">
              {suggestion.activity_name}
            </h4>
            <span className={`px-2 py-1 text-xs rounded-full ${getConfidenceColor(suggestion.confidence)}`}>
              {(suggestion.confidence * 100).toFixed(0)}%
            </span>
          </div>
          
          <div className="text-sm text-gray-600 dark:text-gray-400 mb-2">
            Based on: {suggestion.matching_objects.join(', ')}
          </div>
        </div>
        
        <div className="flex space-x-1 ml-2">
          <button
            onClick={() => onAccept(suggestion.activity_name)}
            disabled={isProcessing}
            className="p-1 text-green-600 hover:bg-green-100 dark:hover:bg-green-900 rounded transition-colors disabled:opacity-50"
            title="Accept suggestion"
          >
            <Check className="w-4 h-4" />
          </button>
          <button
            onClick={() => onReject(suggestion.activity_name)}
            disabled={isProcessing}
            className="p-1 text-red-600 hover:bg-red-100 dark:hover:bg-red-900 rounded transition-colors disabled:opacity-50"
            title="Reject suggestion"
          >
            <X className="w-4 h-4" />
          </button>
        </div>
      </div>
    </div>
  );
};

interface ExistingTagProps {
  tag: ActivityTag;
  onRemove: (activityName: string) => void;
  isProcessing: boolean;
}

const ExistingTag: React.FC<ExistingTagProps> = ({ tag, onRemove, isProcessing }) => {
  const formatDate = (timestamp: number) => {
    return new Date(timestamp * 1000).toLocaleDateString();
  };

  return (
    <div className="flex items-center justify-between p-2 bg-white/10 dark:bg-white/10 rounded-lg">
      <div className="flex items-center space-x-2">
        <Tag className="w-4 h-4 text-gray-400 dark:text-gray-400" />
        <span className="font-medium text-gray-900 dark:text-white capitalize">
          {tag.activity_name}
        </span>
        {tag.is_manual && (
          <span className="px-2 py-1 text-xs bg-white/20 dark:bg-white/20 text-gray-700 dark:text-gray-300 rounded">
            Manual
          </span>
        )}
      </div>
      
      <div className="flex items-center space-x-2">
        <div className="flex items-center space-x-1 text-xs text-gray-600 dark:text-gray-400">
          <Clock className="w-3 h-3" />
          <span>{formatDate(tag.created_at)}</span>
        </div>
        <button
          onClick={() => onRemove(tag.activity_name)}
          disabled={isProcessing}
          className="p-1 text-red-600 dark:text-red-400 hover:bg-red-100 dark:hover:bg-red-900/50 rounded transition-colors disabled:opacity-50"
          title="Remove tag"
        >
          <X className="w-3 h-3" />
        </button>
      </div>
    </div>
  );
};

export const ActivitySuggestions: React.FC<ActivitySuggestionsProps> = ({ 
  photoPath, 
  onActivityAdded 
}) => {
  const [suggestions, setSuggestions] = useState<ActivitySuggestion[]>([]);
  const [existingTags, setExistingTags] = useState<ActivityTag[]>([]);
  const [loading, setLoading] = useState(false);
  const [processing, setProcessing] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [customActivity, setCustomActivity] = useState('');
  const [showCustomInput, setShowCustomInput] = useState(false);

  const { 
    suggestActivitiesForPhoto,
    getActivityTagsForPhoto,
    addActivityTag,
    removeActivityTag,
    rejectActivitySuggestion
  } = useTauri();

  useEffect(() => {
    loadData();
  }, [photoPath]);

  const loadData = async () => {
    try {
      setLoading(true);
      setError(null);
      
      const [suggestionsResult, tagsResult] = await Promise.all([
        suggestActivitiesForPhoto(photoPath),
        getActivityTagsForPhoto(photoPath)
      ]);
      
      setSuggestions(suggestionsResult as ActivitySuggestion[]);
      setExistingTags(tagsResult as ActivityTag[]);
    } catch (err) {
      setError('Failed to load activity data');
      console.error('Failed to load activity data:', err);
    } finally {
      setLoading(false);
    }
  };

  const handleAcceptSuggestion = async (activityName: string) => {
    try {
      setProcessing(true);
      await addActivityTag(photoPath, activityName, false);
      
      // Remove from suggestions and add to existing tags
      setSuggestions(prev => prev.filter(s => s.activity_name !== activityName));
      
      const newTag: ActivityTag = {
        photo_path: photoPath,
        activity_name: activityName,
        confidence: 0.8,
        is_manual: false,
        created_at: Math.floor(Date.now() / 1000)
      };
      
      setExistingTags(prev => [...prev, newTag]);
      onActivityAdded?.(activityName);
    } catch (err) {
      setError('Failed to add activity tag');
      console.error('Failed to add activity tag:', err);
    } finally {
      setProcessing(false);
    }
  };

  const handleRejectSuggestion = async (activityName: string) => {
    try {
      setProcessing(true);
      await rejectActivitySuggestion(photoPath, activityName);
      setSuggestions(prev => prev.filter(s => s.activity_name !== activityName));
    } catch (err) {
      setError('Failed to reject suggestion');
      console.error('Failed to reject suggestion:', err);
    } finally {
      setProcessing(false);
    }
  };

  const handleRemoveTag = async (activityName: string) => {
    try {
      setProcessing(true);
      await removeActivityTag(photoPath, activityName);
      setExistingTags(prev => prev.filter(t => t.activity_name !== activityName));
    } catch (err) {
      setError('Failed to remove tag');
      console.error('Failed to remove tag:', err);
    } finally {
      setProcessing(false);
    }
  };

  const handleAddCustomActivity = async () => {
    if (!customActivity.trim()) return;
    
    try {
      setProcessing(true);
      await addActivityTag(photoPath, customActivity.trim(), true);
      
      const newTag: ActivityTag = {
        photo_path: photoPath,
        activity_name: customActivity.trim(),
        confidence: 1.0,
        is_manual: true,
        created_at: Math.floor(Date.now() / 1000)
      };
      
      setExistingTags(prev => [...prev, newTag]);
      setCustomActivity('');
      setShowCustomInput(false);
      onActivityAdded?.(customActivity.trim());
    } catch (err) {
      setError('Failed to add custom activity');
      console.error('Failed to add custom activity:', err);
    } finally {
      setProcessing(false);
    }
  };

  if (loading) {
    return (
      <div className="p-4 bg-white dark:bg-gray-800 rounded-lg shadow-sm">
        <div className="flex items-center justify-center space-x-2">
          <div className="animate-spin rounded-full h-5 w-5 border-b-2 border-blue-600"></div>
          <span className="text-gray-600 dark:text-gray-400">Loading activities...</span>
        </div>
      </div>
    );
  }

  return (
    <div className="p-4 bg-white dark:bg-gray-800 rounded-lg shadow-sm space-y-4">
      <div className="flex items-center justify-between">
        <h3 className="text-lg font-semibold text-gray-900 dark:text-white">
          Activity Tags
        </h3>
        <button
          onClick={() => setShowCustomInput(!showCustomInput)}
          className="px-3 py-1 text-sm bg-blue-600 text-white rounded hover:bg-blue-700 transition-colors"
        >
          Add Custom
        </button>
      </div>

      {error && (
        <div className="p-3 bg-red-100 dark:bg-red-900 border border-red-400 text-red-700 dark:text-red-300 rounded text-sm">
          {error}
        </div>
      )}

      {/* Custom activity input */}
      {showCustomInput && (
        <div className="flex space-x-2">
          <input
            type="text"
            value={customActivity}
            onChange={(e) => setCustomActivity(e.target.value)}
            onKeyPress={(e) => e.key === 'Enter' && handleAddCustomActivity()}
            placeholder="Enter activity name..."
            className="flex-1 px-3 py-2 border border-gray-300 dark:border-gray-600 rounded bg-white dark:bg-gray-700 text-gray-900 dark:text-white placeholder-gray-500 dark:placeholder-gray-400"
          />
          <button
            onClick={handleAddCustomActivity}
            disabled={!customActivity.trim() || processing}
            className="px-4 py-2 bg-green-600 text-white rounded hover:bg-green-700 disabled:bg-gray-300 disabled:cursor-not-allowed transition-colors"
          >
            Add
          </button>
        </div>
      )}

      {/* Existing tags */}
      {existingTags.length > 0 && (
        <div className="space-y-2">
          <h4 className="text-sm font-medium text-gray-700 dark:text-gray-300">
            Current Activities ({existingTags.length})
          </h4>
          <div className="space-y-2">
            {existingTags.map((tag) => (
              <ExistingTag
                key={tag.activity_name}
                tag={tag}
                onRemove={handleRemoveTag}
                isProcessing={processing}
              />
            ))}
          </div>
        </div>
      )}

      {/* Suggestions */}
      {suggestions.length > 0 && (
        <div className="space-y-2">
          <h4 className="text-sm font-medium text-gray-700 dark:text-gray-300">
            Suggested Activities ({suggestions.length})
          </h4>
          <div className="space-y-2">
            {suggestions.map((suggestion) => (
              <SuggestionItem
                key={suggestion.activity_name}
                suggestion={suggestion}
                onAccept={handleAcceptSuggestion}
                onReject={handleRejectSuggestion}
                isProcessing={processing}
              />
            ))}
          </div>
        </div>
      )}

      {/* Empty state */}
      {existingTags.length === 0 && suggestions.length === 0 && !loading && (
        <div className="text-center py-8 text-gray-500 dark:text-gray-400">
          <Sparkles className="w-12 h-12 mx-auto mb-2 opacity-50" />
          <p>No activity suggestions available</p>
          <p className="text-sm mt-1">Try running object detection first</p>
        </div>
      )}
    </div>
  );
};
