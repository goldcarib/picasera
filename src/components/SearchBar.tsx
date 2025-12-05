import React, { useState, useEffect } from 'react';
import { Search, X } from 'lucide-react';

interface SearchBarProps {
  onSearch: (query: string) => void;
  placeholder?: string;
  photoCount?: number;
  totalCount?: number;
}

export const SearchBar: React.FC<SearchBarProps> = ({ 
  onSearch, 
  placeholder,
  photoCount,
  totalCount
}) => {
  const [query, setQuery] = useState('');

  // Generate dynamic placeholder based on photo count
  const getPlaceholder = () => {
    if (placeholder) return placeholder;
    
    if (photoCount !== undefined && totalCount !== undefined) {
      if (photoCount === totalCount) {
        return `Search ${totalCount.toLocaleString()} ${totalCount === 1 ? 'photo' : 'photos'}...`;
      } else {
        return `Search ${photoCount.toLocaleString()} of ${totalCount.toLocaleString()} photos...`;
      }
    }
    
    return 'Search photos...';
  };

  // Debounce search
  useEffect(() => {
    const timer = setTimeout(() => {
      onSearch(query);
    }, 300);

    return () => clearTimeout(timer);
  }, [query, onSearch]);

  const handleClear = () => {
    setQuery('');
    onSearch('');
  };

  return (
    <div className="relative">
      <div className="relative">
        <Search className="absolute left-3 top-1/2 -translate-y-1/2 w-5 h-5 text-gray-400" />
        <input
          type="text"
          value={query}
          onChange={(e) => setQuery(e.target.value)}
          placeholder={getPlaceholder()}
          autoComplete="off"
          className="w-full pl-10 pr-10 py-2 bg-gray-800 border border-gray-700 rounded-lg text-white placeholder-gray-400 focus:outline-none focus:ring-2 focus:ring-blue-500 focus:border-transparent"
        />
        {query && (
          <button
            onClick={handleClear}
            className="absolute right-3 top-1/2 -translate-y-1/2 text-gray-400 hover:text-white transition-colors"
            aria-label="Clear search"
          >
            <X className="w-5 h-5" />
          </button>
        )}
      </div>
    </div>
  );
};
