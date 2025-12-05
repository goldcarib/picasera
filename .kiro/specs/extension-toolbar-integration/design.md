# Design Document: Extension Toolbar Integration

## Overview

This feature adds dedicated extension toolbar buttons to both the gallery view and fullscreen viewer, providing a reliable and user-friendly way to access installed extensions. The design focuses on creating a dropdown menu system that filters extensions by context, handles photo selection properly, and provides clear visual feedback.

The implementation leverages the existing extension system infrastructure while adding new UI components for toolbar integration. This approach bypasses the current context menu issues by providing an alternative, more maintainable access method.

## Architecture

### High-Level Architecture

```
┌─────────────────────────────────────────────────────────────┐
│                     Frontend (React)                         │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐      │
│  │ GalleryView  │  │FullscreenView│  │ Extension    │      │
│  │ + ExtButton  │  │ + ExtButton  │  │ Store        │      │
│  └──────────────┘  └──────────────┘  └──────────────┘      │
│         │                  │                  │              │
│         └──────────────────┴──────────────────┘              │
│                          │                                   │
│                  ┌───────────────┐                          │
│                  │ ExtensionMenu │                          │
│                  │  Component    │                          │
│                  └───────────────┘                          │
└─────────────────────────────────────────────────────────────┘
                          │
                    Tauri Invoke
                          │
┌─────────────────────────────────────────────────────────────┐
│                     Backend (Rust)                           │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐      │
│  │ Extension    │  │ Extension    │  │ Extension    │      │
│  │ Manager      │  │ Process      │  │ Registry     │      │
│  └──────────────┘  └──────────────┘  └──────────────┘      │
└─────────────────────────────────────────────────────────────┘
```

### Data Flow

**Extension Menu Opening Flow:**
```
User clicks extension button
    ↓
Component loads extensions from store
    ↓
Filter extensions by context (gallery/viewer)
    ↓
Filter by photo selection state
    ↓
Render dropdown menu with available extensions
    ↓
User selects extension action
    ↓
Invoke extension with photo paths
    ↓
Show loading indicator
    ↓
Extension processes photos
    ↓
Show success/error notification
```

## Components and Interfaces

### Frontend Components

#### 1. ExtensionToolbarButton Component

```typescript
interface ExtensionToolbarButtonProps {
  context: 'gallery' | 'viewer';
  selectedPhotos?: string[];
  currentPhoto?: string;
  className?: string;
}

export const ExtensionToolbarButton: React.FC<ExtensionToolbarButtonProps> = ({
  context,
  selectedPhotos = [],
  currentPhoto,
  className = '',
}) => {
  const [isOpen, setIsOpen] = useState(false);
  const [isProcessing, setIsProcessing] = useState(false);
  const { extensions, loadExtensions } = useExtensionStore();
  
  // Filter extensions by context
  const availableExtensions = useMemo(() => {
    return extensions.filter(ext => {
      const hooks = ext.ui_hooks || [];
      if (context === 'gallery') {
        return hooks.some(h => 
          h.hook_type === 'gallery_view' || 
          h.hook_type === 'gallery_toolbar'
        );
      } else {
        return hooks.some(h => h.hook_type === 'viewer_toolbar');
      }
    });
  }, [extensions, context]);
  
  // Don't show button if no extensions available
  if (availableExtensions.length === 0) {
    return null;
  }
  
  const handleExtensionAction = async (extensionId: string, action: string) => {
    setIsProcessing(true);
    try {
      const photos = context === 'viewer' && currentPhoto 
        ? [currentPhoto] 
        : selectedPhotos;
      
      await invokeExtension(extensionId, action, photos);
      toast.success('Extension completed successfully');
    } catch (error) {
      toast.error(`Extension failed: ${error}`);
    } finally {
      setIsProcessing(false);
      setIsOpen(false);
    }
  };
  
  return (
    <div className="relative">
      <button
        onClick={() => setIsOpen(!isOpen)}
        className={`toolbar-button ${isOpen ? 'active' : ''} ${className}`}
        disabled={isProcessing}
      >
        {isProcessing ? (
          <Loader2 className="w-5 h-5 animate-spin" />
        ) : (
          <Puzzle className="w-5 h-5" />
        )}
      </button>
      
      {isOpen && (
        <ExtensionMenu
          extensions={availableExtensions}
          context={context}
          selectedPhotos={selectedPhotos}
          currentPhoto={currentPhoto}
          onAction={handleExtensionAction}
          onClose={() => setIsOpen(false)}
        />
      )}
    </div>
  );
};
```

#### 2. ExtensionMenu Component

```typescript
interface ExtensionMenuProps {
  extensions: Extension[];
  context: 'gallery' | 'viewer';
  selectedPhotos: string[];
  currentPhoto?: string;
  onAction: (extensionId: string, action: string) => void;
  onClose: () => void;
}

export const ExtensionMenu: React.FC<ExtensionMenuProps> = ({
  extensions,
  context,
  selectedPhotos,
  currentPhoto,
  onAction,
  onClose,
}) => {
  const menuRef = useRef<HTMLDivElement>(null);
  
  // Close on click outside
  useEffect(() => {
    const handleClickOutside = (event: MouseEvent) => {
      if (menuRef.current && !menuRef.current.contains(event.target as Node)) {
        onClose();
      }
    };
    
    document.addEventListener('mousedown', handleClickOutside);
    return () => document.removeEventListener('mousedown', handleClickOutside);
  }, [onClose]);
  
  // Close on Escape key
  useEffect(() => {
    const handleEscape = (event: KeyboardEvent) => {
      if (event.key === 'Escape') {
        onClose();
      }
    };
    
    document.addEventListener('keydown', handleEscape);
    return () => document.removeEventListener('keydown', handleEscape);
  }, [onClose]);
  
  const getPhotoCount = () => {
    if (context === 'viewer') return 1;
    return selectedPhotos.length;
  };
  
  const isActionDisabled = (extension: Extension) => {
    const photoCount = getPhotoCount();
    
    // Check if extension requires selection
    if (context === 'gallery' && photoCount === 0) {
      return true;
    }
    
    // Check if extension requires multiple photos
    const requiresMultiple = extension.ui_hooks?.some(h => 
      h.label?.toLowerCase().includes('batch') ||
      h.label?.toLowerCase().includes('multiple')
    );
    
    if (requiresMultiple && photoCount < 2) {
      return true;
    }
    
    return false;
  };
  
  const getDisabledReason = (extension: Extension) => {
    const photoCount = getPhotoCount();
    
    if (context === 'gallery' && photoCount === 0) {
      return 'No photos selected';
    }
    
    const requiresMultiple = extension.ui_hooks?.some(h => 
      h.label?.toLowerCase().includes('batch') ||
      h.label?.toLowerCase().includes('multiple')
    );
    
    if (requiresMultiple && photoCount < 2) {
      return 'Requires multiple photos';
    }
    
    return '';
  };
  
  return (
    <div
      ref={menuRef}
      className="absolute right-0 top-full mt-2 w-64 bg-gray-800 rounded-lg shadow-xl border border-gray-700 py-2 z-50"
    >
      <div className="px-3 py-2 text-xs text-gray-400 border-b border-gray-700">
        Extensions ({extensions.length})
      </div>
      
      {extensions.map(extension => {
        const disabled = isActionDisabled(extension);
        const disabledReason = getDisabledReason(extension);
        const hooks = extension.ui_hooks?.filter(h => {
          if (context === 'gallery') {
            return h.hook_type === 'gallery_view' || h.hook_type === 'gallery_toolbar';
          }
          return h.hook_type === 'viewer_toolbar';
        }) || [];
        
        return (
          <div key={extension.id} className="border-b border-gray-700 last:border-0">
            <div className="px-3 py-2">
              <div className="flex items-center gap-2 mb-1">
                <ExtensionIcon extension={extension} size={20} />
                <span className="text-sm font-medium text-white">
                  {extension.name}
                </span>
              </div>
              
              {hooks.map(hook => (
                <button
                  key={hook.label}
                  onClick={() => !disabled && onAction(extension.id, hook.label)}
                  disabled={disabled}
                  className={`
                    w-full text-left px-2 py-1.5 rounded text-sm
                    ${disabled 
                      ? 'text-gray-500 cursor-not-allowed' 
                      : 'text-gray-300 hover:bg-gray-700 cursor-pointer'
                    }
                  `}
                  title={disabled ? disabledReason : hook.label}
                >
                  {hook.label}
                </button>
              ))}
            </div>
          </div>
        );
      })}
      
      {extensions.length === 0 && (
        <div className="px-3 py-4 text-center text-gray-500 text-sm">
          No extensions available for this context
        </div>
      )}
    </div>
  );
};
```

#### 3. ExtensionIcon Component

```typescript
interface ExtensionIconProps {
  extension: Extension;
  size?: number;
  className?: string;
}

export const ExtensionIcon: React.FC<ExtensionIconProps> = ({
  extension,
  size = 20,
  className = '',
}) => {
  const [iconError, setIconError] = useState(false);
  
  // Try to load custom icon
  if (extension.icon && !iconError) {
    return (
      <img
        src={extension.icon}
        alt={extension.name}
        width={size}
        height={size}
        className={className}
        onError={() => setIconError(true)}
      />
    );
  }
  
  // Fallback to default icon
  return <Puzzle size={size} className={className} />;
};
```

#### 4. Integration into GalleryView

```typescript
// In GalleryView.tsx header section
<div className="flex items-center gap-2">
  {/* Existing buttons */}
  <button onClick={handleSettings}>
    <Settings className="w-5 h-5" />
  </button>
  
  {/* NEW: Extension toolbar button */}
  <ExtensionToolbarButton
    context="gallery"
    selectedPhotos={selectedPhotoIds}
  />
</div>
```

#### 5. Integration into FullscreenViewer

```typescript
// In FullscreenViewer.tsx header section
<div className="flex items-center gap-2">
  {/* Existing buttons */}
  <button onClick={handleEdit}>
    <Edit className="w-5 h-5" />
  </button>
  
  {/* NEW: Extension toolbar button */}
  <ExtensionToolbarButton
    context="viewer"
    currentPhoto={currentPhoto?.path}
  />
  
  <button onClick={onClose}>
    <X className="w-5 h-5" />
  </button>
</div>
```

### Backend Integration

The backend extension system already exists and doesn't need changes. The frontend will use existing commands:

```typescript
// Existing extension commands (no changes needed)
invoke('get_extensions') // Get all extensions
invoke('invoke_extension', { extensionId, action, photos }) // Invoke extension
invoke('get_extension_status', { extensionId }) // Check status
```

## Data Models

### TypeScript Types (Existing)

```typescript
export interface Extension {
  id: string;
  name: string;
  version: string;
  description: string;
  author: string;
  icon?: string;
  enabled: boolean;
  ui_hooks?: UiHook[];
}

export interface UiHook {
  hook_type: 'context_menu' | 'gallery_view' | 'gallery_toolbar' | 'viewer_toolbar';
  label: string;
  icon?: string;
}
```

### Extension Store Updates

```typescript
interface ExtensionStore {
  extensions: Extension[];
  loading: boolean;
  error: string | null;
  
  // Actions
  loadExtensions: () => Promise<void>;
  invokeExtension: (extensionId: string, action: string, photos: string[]) => Promise<void>;
  refreshExtensions: () => Promise<void>;
  
  // Selectors
  getExtensionsByContext: (context: 'gallery' | 'viewer') => Extension[];
  getEnabledExtensions: () => Extension[];
}

export const useExtensionStore = create<ExtensionStore>((set, get) => ({
  extensions: [],
  loading: false,
  error: null,
  
  loadExtensions: async () => {
    set({ loading: true, error: null });
    try {
      const extensions = await invoke<Extension[]>('get_extensions');
      set({ extensions, loading: false });
    } catch (error) {
      set({ error: String(error), loading: false });
    }
  },
  
  invokeExtension: async (extensionId, action, photos) => {
    await invoke('invoke_extension', { extensionId, action, photos });
  },
  
  refreshExtensions: async () => {
    await get().loadExtensions();
  },
  
  getExtensionsByContext: (context) => {
    const { extensions } = get();
    return extensions.filter(ext => {
      const hooks = ext.ui_hooks || [];
      if (context === 'gallery') {
        return hooks.some(h => 
          h.hook_type === 'gallery_view' || 
          h.hook_type === 'gallery_toolbar'
        );
      }
      return hooks.some(h => h.hook_type === 'viewer_toolbar');
    });
  },
  
  getEnabledExtensions: () => {
    return get().extensions.filter(ext => ext.enabled);
  },
}));
```

## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system-essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*

### Property 1: Extension button visibility
*For any* application state, the extension toolbar button should be visible if and only if there are enabled extensions with hooks matching the current context.
**Validates: Requirements 1.2, 1.3, 2.2, 2.3**

### Property 2: Context-based filtering
*For any* extension menu opened in gallery context, all displayed extensions should have at least one hook with type 'gallery_view' or 'gallery_toolbar'.
**Validates: Requirements 5.1**

### Property 3: Viewer context filtering
*For any* extension menu opened in viewer context, all displayed extensions should have at least one hook with type 'viewer_toolbar'.
**Validates: Requirements 5.2**

### Property 4: Photo selection requirement
*For any* extension action that requires photo selection, it should be disabled when no photos are selected in gallery context.
**Validates: Requirements 1.5, 5.5**

### Property 5: Current photo passing
*For any* extension invoked from viewer context, the system should pass exactly one photo path (the current photo).
**Validates: Requirements 2.5**

### Property 6: Selected photos passing
*For any* extension invoked from gallery context, the system should pass all selected photo paths.
**Validates: Requirements 4.1, 9.1**

### Property 7: Icon fallback
*For any* extension with a missing or invalid icon, the system should display a default fallback icon.
**Validates: Requirements 8.3**

### Property 8: Menu closure on outside click
*For any* open extension menu, clicking outside the menu should close it.
**Validates: Requirements 7.4**

### Property 9: Menu closure on escape
*For any* open extension menu, pressing the Escape key should close it.
**Validates: Requirements 7.4**

### Property 10: Extension state synchronization
*For any* change to installed extensions, the extension menu should reflect the change without requiring app restart.
**Validates: Requirements 10.1, 10.2**

## Error Handling

### Frontend Error Scenarios

1. **Extension invocation fails**
   - Show toast notification with error message
   - Log error details to console
   - Reset processing state
   - Keep menu open for retry

2. **Extension list load fails**
   - Show error state in button tooltip
   - Provide retry mechanism
   - Log error for debugging
   - Hide button if critical failure

3. **Extension icon load fails**
   - Fall back to default icon
   - Log warning
   - Continue rendering menu

4. **No extensions available**
   - Hide toolbar button completely
   - No error message needed
   - Clean UI without clutter

### User Feedback

1. **Processing state**
   - Show spinner on button
   - Disable button during processing
   - Show progress for multi-photo operations

2. **Success feedback**
   - Toast notification with success message
   - Close menu automatically
   - Refresh gallery if needed

3. **Error feedback**
   - Toast notification with error details
   - Keep menu open for retry
   - Provide actionable error messages

## Testing Strategy

### Unit Testing

**Frontend Components:**
- Test ExtensionToolbarButton renders correctly
- Test context-based filtering logic
- Test photo selection state handling
- Test menu open/close behavior
- Test keyboard navigation
- Test icon fallback logic

**Store Logic:**
- Test extension loading
- Test context filtering
- Test enabled/disabled filtering
- Test extension invocation

### Integration Testing

1. **Gallery context**
   - Open extension menu in gallery
   - Verify only gallery extensions shown
   - Select photos and invoke extension
   - Verify correct photos passed

2. **Viewer context**
   - Open extension menu in viewer
   - Verify only viewer extensions shown
   - Invoke extension
   - Verify current photo passed

3. **Multi-photo selection**
   - Select multiple photos
   - Invoke batch extension
   - Verify all photos processed
   - Verify progress feedback

### Manual Testing

1. **Visual appearance**
   - Button styling matches app theme
   - Menu positioning correct
   - Icons display properly
   - Disabled states clear

2. **User interactions**
   - Click button opens menu
   - Click outside closes menu
   - Escape key closes menu
   - Extension actions work

3. **Edge cases**
   - No extensions installed
   - All extensions disabled
   - Extension with no icon
   - Extension invocation fails

## Implementation Notes

### Phase 1: Core Components
1. Create ExtensionToolbarButton component
2. Create ExtensionMenu component
3. Create ExtensionIcon component
4. Add to extension store

### Phase 2: Gallery Integration
1. Add button to GalleryView header
2. Wire up selected photos
3. Test with existing extensions
4. Handle edge cases

### Phase 3: Viewer Integration
1. Add button to FullscreenViewer header
2. Wire up current photo
3. Test with existing extensions
4. Handle edge cases

### Phase 4: Polish
1. Add keyboard navigation
2. Add loading states
3. Add error handling
4. Add tooltips and feedback
5. Test accessibility

## Performance Considerations

1. **Extension filtering**
   - Use useMemo for filtered lists
   - Cache results per context
   - Avoid re-filtering on every render

2. **Menu rendering**
   - Lazy render menu (only when open)
   - Virtualize if many extensions
   - Optimize icon loading

3. **Store updates**
   - Debounce extension list refreshes
   - Use selective re-renders
   - Avoid unnecessary state updates

## Accessibility

1. **Keyboard navigation**
   - Tab to button
   - Enter/Space to open menu
   - Arrow keys to navigate items
   - Enter to select item
   - Escape to close

2. **Screen readers**
   - Proper ARIA labels
   - Announce menu state
   - Announce disabled states
   - Describe icons

3. **Visual indicators**
   - Clear focus states
   - High contrast for disabled items
   - Visible loading states
   - Clear error messages

## Security Considerations

1. **Extension invocation**
   - Validate photo paths before passing
   - Sanitize extension IDs
   - Handle malicious extensions gracefully

2. **Icon loading**
   - Validate icon URLs
   - Handle CORS issues
   - Prevent XSS through icons

3. **Error messages**
   - Don't expose internal paths
   - Sanitize error text
   - Log sensitive details separately
