import React, { useState, useEffect, useRef, useCallback } from 'react';
import { X } from 'lucide-react';
import { Tag } from '../../types';
import { useTauri } from '../../hooks/useTauri';
import { TagChip } from './TagChip';

interface TagEditorDialogProps {
  isOpen: boolean;
  onClose: () => void;
  onSave: (tags: { name: string; category?: string }[]) => Promise<void>;
  currentTags: Tag[];
  photoName?: string;
  photoCount?: number;
}

export const TagEditorDialog: React.FC<TagEditorDialogProps> = ({
  isOpen,
  onClose,
  onSave,
  currentTags,
  photoName,
  photoCount = 1,
}) => {
  const [inputValue, setInputValue] = useState('');
  const [tags, setTags] = useState<{ name: string; category?: string }[]>([]);
  const [isSaving, setIsSaving] = useState(false);
  const [suggestions, setSuggestions] = useState<Tag[]>([]);
  const [showSuggestions, setShowSuggestions] = useState(false);
  const [selectedSuggestionIndex, setSelectedSuggestionIndex] = useState(-1);
  const inputRef = useRef<HTMLInputElement>(null);
  const suggestionsRef = useRef<HTMLDivElement>(null);
  const debounceTimerRef = useRef<number | null>(null);
  const { searchTags } = useTauri();

  // Initialize tags from currentTags when dialog opens
  useEffect(() => {
    if (isOpen) {
      setTags(currentTags.map(t => ({ name: t.name, category: t.category })));
      setInputValue('');
      setSuggestions([]);
      setShowSuggestions(false);
      setSelectedSuggestionIndex(-1);
    }
  }, [isOpen]); // Only reset when dialog opens, not when currentTags changes

  // Debounced search for autocomplete
  const debouncedSearch = useCallback(async (query: string, currentTags: { name: string; category?: string }[]) => {
    if (!query.trim()) {
      setSuggestions([]);
      setShowSuggestions(false);
      return;
    }

    try {
      const results = await searchTags(query);
      
      // Filter out tags already applied to photo
      const existingTagNames = currentTags.map(t => t.name.toLowerCase());
      const filteredResults = results.filter(
        tag => !existingTagNames.includes(tag.name.toLowerCase())
      );
      
      setSuggestions(filteredResults);
      setShowSuggestions(filteredResults.length > 0);
      setSelectedSuggestionIndex(-1);
    } catch (error) {
      console.error('Failed to search tags:', error);
      setSuggestions([]);
      setShowSuggestions(false);
    }
  }, [searchTags]); // Only depend on searchTags, pass tags as parameter

  // Handle input change with debouncing
  useEffect(() => {
    // Clear existing timer
    if (debounceTimerRef.current) {
      clearTimeout(debounceTimerRef.current);
    }

    // Set new timer for 300ms
    debounceTimerRef.current = setTimeout(() => {
      debouncedSearch(inputValue, tags);
    }, 300);

    // Cleanup
    return () => {
      if (debounceTimerRef.current) {
        clearTimeout(debounceTimerRef.current);
      }
    };
  }, [inputValue, tags, debouncedSearch]); // Depend on all values used

  // Close suggestions when clicking outside
  useEffect(() => {
    const handleClickOutside = (event: MouseEvent) => {
      if (
        suggestionsRef.current &&
        !suggestionsRef.current.contains(event.target as Node) &&
        inputRef.current &&
        !inputRef.current.contains(event.target as Node)
      ) {
        setShowSuggestions(false);
      }
    };

    document.addEventListener('mousedown', handleClickOutside);
    return () => {
      document.removeEventListener('mousedown', handleClickOutside);
    };
  }, []);

  const handleInputKeyDown = (e: React.KeyboardEvent<HTMLInputElement>) => {
    // Handle arrow keys for suggestion navigation
    if (showSuggestions && suggestions.length > 0) {
      if (e.key === 'ArrowDown') {
        e.preventDefault();
        setSelectedSuggestionIndex(prev => 
          prev < suggestions.length - 1 ? prev + 1 : prev
        );
        return;
      }
      
      if (e.key === 'ArrowUp') {
        e.preventDefault();
        setSelectedSuggestionIndex(prev => prev > 0 ? prev - 1 : -1);
        return;
      }
      
      if (e.key === 'Enter' && selectedSuggestionIndex >= 0) {
        e.preventDefault();
        selectSuggestion(suggestions[selectedSuggestionIndex]);
        return;
      }
      
      if (e.key === 'Escape') {
        e.preventDefault();
        setShowSuggestions(false);
        setSelectedSuggestionIndex(-1);
        return;
      }
    }
    
    // Handle Enter and comma for adding tags
    if (e.key === 'Enter' || e.key === ',') {
      e.preventDefault();
      addTagsFromInput();
    }
  };

  const selectSuggestion = (suggestion: Tag) => {
    // Add the selected tag
    setTags([...tags, { name: suggestion.name, category: suggestion.category }]);
    setInputValue('');
    setSuggestions([]);
    setShowSuggestions(false);
    setSelectedSuggestionIndex(-1);
    
    // Focus back on input
    inputRef.current?.focus();
  };

  const addTagsFromInput = () => {
    if (!inputValue.trim()) return;

    // Split by comma, trim whitespace, remove duplicates
    const newTagNames = inputValue
      .split(',')
      .map(t => t.trim())
      .filter(t => t.length > 0)
      .filter(t => !tags.some(existing => existing.name.toLowerCase() === t.toLowerCase()));

    if (newTagNames.length > 0) {
      setTags([...tags, ...newTagNames.map(name => ({ name }))]);
      setInputValue('');
      setSuggestions([]);
      setShowSuggestions(false);
    }
  };

  const removeTag = (index: number) => {
    setTags(tags.filter((_, i) => i !== index));
  };

  const updateTagCategory = (index: number, category: string) => {
    const newTags = [...tags];
    newTags[index] = { ...newTags[index], category: category || undefined };
    setTags(newTags);
  };

  const handleSave = async () => {
    setIsSaving(true);
    try {
      await onSave(tags);
      onClose();
    } catch (error) {
      console.error('Failed to save tags:', error);
      alert('Failed to save tags. Please try again.');
    } finally {
      setIsSaving(false);
    }
  };

  const handleCancel = () => {
    onClose();
  };

  if (!isOpen) return null;

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/50">
      <div className="bg-neutral-900 rounded-lg shadow-xl w-full max-w-2xl mx-4 max-h-[80vh] flex flex-col">
        {/* Header */}
        <div className="flex items-center justify-between p-6 border-b border-neutral-800">
          <div>
            <h2 className="text-xl font-semibold text-white">
              {photoCount > 1 ? `Edit Tags (${photoCount} photos)` : 'Edit Tags'}
            </h2>
            {photoName && photoCount === 1 && (
              <p className="text-sm text-neutral-400 mt-1">{photoName}</p>
            )}
          </div>
          <button
            onClick={handleCancel}
            className="text-neutral-400 hover:text-white transition-colors"
          >
            <X className="w-5 h-5" />
          </button>
        </div>

        {/* Content */}
        <div className="flex-1 overflow-y-auto p-6">
          {/* Input Field with Autocomplete */}
          <div className="mb-6 relative">
            <label className="block text-sm font-medium text-neutral-300 mb-2">
              Add Tags (comma-separated)
            </label>
            <input
              ref={inputRef}
              type="text"
              value={inputValue}
              onChange={(e) => setInputValue(e.target.value)}
              onKeyDown={handleInputKeyDown}
              placeholder="e.g., vacation, beach, sunset"
              className="w-full px-4 py-2 bg-neutral-800 border border-neutral-700 rounded-lg text-white placeholder-neutral-500 focus:outline-none focus:ring-2 focus:ring-neutral-600"
            />
            
            {/* Autocomplete Dropdown */}
            {showSuggestions && suggestions.length > 0 && (
              <div
                ref={suggestionsRef}
                className="absolute z-10 w-full mt-1 bg-neutral-800 border border-neutral-700 rounded-lg shadow-lg max-h-60 overflow-y-auto"
              >
                {suggestions.map((suggestion, index) => (
                  <button
                    key={suggestion.id}
                    type="button"
                    onClick={() => selectSuggestion(suggestion)}
                    className={`w-full px-4 py-2 text-left hover:bg-neutral-700 transition-colors ${
                      index === selectedSuggestionIndex ? 'bg-neutral-700' : ''
                    }`}
                  >
                    <div className="flex items-center justify-between">
                      <span className="text-white">{suggestion.name}</span>
                      <div className="flex items-center gap-2">
                        {suggestion.category && (
                          <span className="text-xs text-neutral-400 bg-neutral-900 px-2 py-1 rounded">
                            {suggestion.category}
                          </span>
                        )}
                        <span className="text-xs text-neutral-500">
                          {suggestion.usage_count} {suggestion.usage_count === 1 ? 'use' : 'uses'}
                        </span>
                      </div>
                    </div>
                  </button>
                ))}
              </div>
            )}
            
            <p className="text-xs text-neutral-500 mt-1">
              Press Enter or comma to add tags. Use arrow keys to navigate suggestions.
            </p>
          </div>

          {/* Current Tags */}
          {tags.length > 0 && (
            <div>
              <label className="block text-sm font-medium text-neutral-300 mb-3">
                Current Tags ({tags.length})
              </label>
              <div className="space-y-2">
                {tags.map((tag, index) => (
                  <div
                    key={index}
                    className="flex items-center gap-3 p-3 bg-neutral-800 rounded-lg"
                  >
                    <div className="flex-1">
                      <TagChip
                        tag={tag.name}
                        category={tag.category}
                        onRemove={() => removeTag(index)}
                        size="medium"
                      />
                    </div>
                    <select
                      value={tag.category || ''}
                      onChange={(e) => updateTagCategory(index, e.target.value)}
                      className="px-3 py-1 bg-neutral-700 border border-neutral-600 rounded text-sm text-neutral-300 focus:outline-none focus:ring-2 focus:ring-neutral-600"
                    >
                      <option value="">No Category</option>
                      <option value="People">People</option>
                      <option value="Places">Places</option>
                      <option value="Events">Events</option>
                      <option value="Things">Things</option>
                      <option value="Activities">Activities</option>
                      <option value="Other">Other</option>
                    </select>
                  </div>
                ))}
              </div>
            </div>
          )}

          {tags.length === 0 && (
            <div className="text-center py-8 text-neutral-500">
              No tags added yet. Type tags above and press Enter.
            </div>
          )}
        </div>

        {/* Footer */}
        <div className="flex items-center justify-end gap-3 p-6 border-t border-neutral-800">
          <button
            onClick={handleCancel}
            disabled={isSaving}
            className="px-4 py-2 text-neutral-300 hover:text-white transition-colors disabled:opacity-50"
          >
            Cancel
          </button>
          <button
            onClick={handleSave}
            disabled={isSaving}
            className="px-6 py-2 bg-white/10 hover:bg-white/20 text-white rounded-lg transition-colors disabled:opacity-50"
          >
            {isSaving ? 'Saving...' : 'Save'}
          </button>
        </div>
      </div>
    </div>
  );
}