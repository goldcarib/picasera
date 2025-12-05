# Accessibility & Contrast Audit

## Summary

Comprehensive accessibility audit of the main screen components, focusing on WCAG 2.1 AA compliance, color contrast ratios, keyboard navigation, and screen reader support.

---

## Color Contrast Analysis

### WCAG 2.1 AA Requirements
- **Normal text**: Minimum 4.5:1 contrast ratio
- **Large text** (18pt+ or 14pt+ bold): Minimum 3:1 contrast ratio
- **UI components**: Minimum 3:1 contrast ratio

---

## 1. Sidebar - Album List

### Current State

**"All Photos" Button (Selected)**
```css
bg-white/20 text-white
Background: rgba(255, 255, 255, 0.2) on gray-800 (#1f2937)
Text: white (#ffffff)
```
- **Contrast Ratio**: ~15:1 (white text on dark background) ✅ EXCELLENT
- **Background visibility**: May be too subdued

**"All Photos" Button (Unselected)**
```css
bg-gray-800 text-gray-300 hover:bg-gray-700
Background: #1f2937
Text: #d1d5db (gray-300)
```
- **Contrast Ratio**: ~9.5:1 ✅ EXCELLENT
- **Issue**: Might be TOO subdued - hard to distinguish from background

**Album Buttons (Selected)**
```css
bg-white/20 text-white
```
- **Contrast Ratio**: ~15:1 ✅ EXCELLENT
- **Issue**: Selected state may not be prominent enough

**Album Buttons (Unselected)**
```css
bg-gray-800 text-gray-300
```
- **Contrast Ratio**: ~9.5:1 ✅ EXCELLENT
- **Issue**: Very subtle, blends into sidebar background

---

## 2. Header Controls

**Icon Buttons (Inactive)**
```css
text-gray-400 hover:text-white
```
- **Contrast Ratio**: ~6:1 (gray-400 on gray-800) ✅ GOOD
- **Hover**: ~15:1 ✅ EXCELLENT

**Dropdowns (Year/Month)**
```css
bg-gray-700 text-white border-gray-600
```
- **Contrast Ratio**: ~15:1 ✅ EXCELLENT
- **Border**: ~4:1 ✅ GOOD

**"Select" Button (Active)**
```css
bg-white/90 hover:bg-white text-black
```
- **Contrast Ratio**: ~18:1 ✅ EXCELLENT

**"Select" Button (Inactive)**
```css
bg-gray-700 hover:bg-gray-600 text-white
```
- **Contrast Ratio**: ~12:1 ✅ EXCELLENT

---

## 3. Accessibility Issues Found

### 🔴 CRITICAL Issues

1. **Album Selection - Low Visual Prominence**
   - **Issue**: Selected album uses `bg-white/20` which is very subtle
   - **Impact**: Users may not clearly see which album is selected
   - **WCAG**: Fails 1.4.11 (Non-text Contrast) - UI component contrast < 3:1
   - **Recommendation**: Increase to `bg-white/30` or add border

2. **Unselected Albums - Too Subdued**
   - **Issue**: `bg-gray-800` on `bg-gray-800` sidebar = no contrast
   - **Impact**: Albums blend into background, hard to identify as clickable
   - **WCAG**: Fails 1.4.11 (Non-text Contrast)
   - **Recommendation**: Use `bg-gray-700` for unselected state

3. **Missing Focus Indicators**
   - **Issue**: No visible focus ring on keyboard navigation
   - **Impact**: Keyboard users can't see where they are
   - **WCAG**: Fails 2.4.7 (Focus Visible)
   - **Recommendation**: Add `focus:ring-2 focus:ring-white/40` to all interactive elements

### ⚠️ MODERATE Issues

4. **Icon-Only Buttons in Collapsed Sidebar**
   - **Issue**: No text labels, only tooltips
   - **Impact**: Screen reader users may not understand purpose
   - **WCAG**: Passes (has aria-label) but could be better
   - **Recommendation**: Already has aria-label ✅

5. **Color as Only Indicator**
   - **Issue**: Selected state only indicated by background color
   - **Impact**: Color-blind users may not distinguish
   - **WCAG**: Fails 1.4.1 (Use of Color)
   - **Recommendation**: Add icon or border to selected state

6. **Small Touch Targets**
   - **Issue**: Some buttons are < 44x44px (WCAG 2.5.5)
   - **Impact**: Hard to tap on mobile/touch devices
   - **Recommendation**: Increase padding on icon buttons

### ✅ GOOD Practices Found

1. **Semantic HTML**: Proper use of `<button>`, `<select>`, `<aside>`
2. **ARIA Labels**: Present on icon-only buttons
3. **Keyboard Support**: Tab navigation works
4. **Text Contrast**: All text meets WCAG AA (4.5:1+)

---

## 4. Recommended Fixes

### Fix 1: Improve Album Selection Contrast

**Current:**
```typescript
className={`... ${
  selectedAlbumId === null
    ? 'bg-white/20 text-white'  // Too subtle
    : 'bg-gray-800 text-gray-300 hover:bg-gray-700'  // Blends in
}`}
```

**Recommended:**
```typescript
className={`... ${
  selectedAlbumId === null
    ? 'bg-white/30 text-white border-2 border-white/40'  // More prominent
    : 'bg-gray-700/50 text-gray-300 hover:bg-gray-700 border-2 border-transparent'  // Visible
}`}
```

### Fix 2: Add Focus Indicators

**Add to all interactive elements:**
```typescript
className="... focus:outline-none focus:ring-2 focus:ring-white/50 focus:ring-offset-2 focus:ring-offset-gray-900"
```

### Fix 3: Add Visual Indicator for Selected State

**Add checkmark or dot to selected albums:**
```typescript
{selectedAlbumId === album.id && (
  <div className="w-2 h-2 rounded-full bg-white absolute top-2 right-2" />
)}
```

### Fix 4: Increase Touch Target Size

**Current:**
```typescript
className="p-1 hover:bg-gray-700 rounded"  // Too small
```

**Recommended:**
```typescript
className="p-2 hover:bg-gray-700 rounded min-w-[44px] min-h-[44px] flex items-center justify-center"
```

---

## 5. Specific Component Fixes

### AlbumList.tsx

**Line 119-125: "All Photos" Button**
```typescript
// BEFORE
className={`w-full flex items-center justify-between p-3 rounded-lg transition-colors ${
  selectedAlbumId === null
    ? 'bg-white/20 text-white'
    : 'bg-gray-800 text-gray-300 hover:bg-gray-700'
}`}

// AFTER - Better contrast and focus
className={`w-full flex items-center justify-between p-3 rounded-lg transition-colors focus:outline-none focus:ring-2 focus:ring-white/50 ${
  selectedAlbumId === null
    ? 'bg-white/30 text-white border-2 border-white/30'
    : 'bg-gray-700/50 text-gray-300 hover:bg-gray-700 hover:text-white border-2 border-transparent'
}`}
```

**Line 165-172: Album Buttons**
```typescript
// BEFORE
className={`w-full flex items-center justify-between p-3 rounded-lg transition-colors ${
  selectedAlbumId === album.id
    ? 'bg-white/20 text-white'
    : dragOverAlbumId === album.id
    ? 'bg-white/10 border-2 border-white/40 text-white'
    : 'bg-gray-800 text-gray-300 hover:bg-gray-700'
}`}

// AFTER - Better contrast
className={`w-full flex items-center justify-between p-3 rounded-lg transition-colors focus:outline-none focus:ring-2 focus:ring-white/50 ${
  selectedAlbumId === album.id
    ? 'bg-white/30 text-white border-2 border-white/30'
    : dragOverAlbumId === album.id
    ? 'bg-white/10 border-2 border-white/40 text-white'
    : 'bg-gray-700/50 text-gray-300 hover:bg-gray-700 hover:text-white border-2 border-transparent'
}`}
```

### GalleryView.tsx

**Collapsed Sidebar Album Icons (Line 710-720)**
```typescript
// BEFORE
className={`p-2 rounded-lg transition-colors ${
  selectedAlbumId === album.id
    ? 'bg-gray-700 text-white'
    : 'text-gray-400 hover:bg-gray-700 hover:text-white'
}`}

// AFTER - Better contrast and focus
className={`p-2 rounded-lg transition-colors focus:outline-none focus:ring-2 focus:ring-white/50 min-w-[44px] min-h-[44px] flex items-center justify-center ${
  selectedAlbumId === album.id
    ? 'bg-white/30 text-white border-2 border-white/30'
    : 'text-gray-400 hover:bg-gray-700 hover:text-white border-2 border-transparent'
}`}
```

---

## 6. Testing Checklist

### Visual Testing
- [ ] Selected album clearly visible in both light and dark environments
- [ ] Unselected albums distinguishable from background
- [ ] Hover states provide clear feedback
- [ ] Focus indicators visible when tabbing

### Keyboard Testing
- [ ] Tab through all interactive elements
- [ ] Focus indicator visible on each element
- [ ] Enter/Space activates buttons
- [ ] Escape closes dialogs

### Screen Reader Testing
- [ ] All buttons have descriptive labels
- [ ] Selected state announced
- [ ] Album count announced
- [ ] Icon-only buttons have aria-label

### Color Blind Testing
- [ ] Selected state distinguishable without color (use border/icon)
- [ ] Hover states work for all color vision types
- [ ] No information conveyed by color alone

---

## 7. Contrast Ratio Summary

| Element | Current | Ratio | Status | Recommended |
|---------|---------|-------|--------|-------------|
| Selected Album BG | `white/20` | ~2:1 | ❌ FAIL | `white/30` + border |
| Unselected Album BG | `gray-800` | ~1:1 | ❌ FAIL | `gray-700/50` |
| Selected Album Text | `white` | ~15:1 | ✅ PASS | Keep |
| Unselected Album Text | `gray-300` | ~9.5:1 | ✅ PASS | Keep |
| Icon Buttons | `gray-400` | ~6:1 | ✅ PASS | Keep |
| Dropdowns | `white` on `gray-700` | ~15:1 | ✅ PASS | Keep |

---

## 8. Priority Recommendations

### HIGH PRIORITY (Implement First)
1. ✅ Increase selected album background: `bg-white/20` → `bg-white/30`
2. ✅ Add border to selected state: `border-2 border-white/30`
3. ✅ Change unselected albums: `bg-gray-800` → `bg-gray-700/50`
4. ✅ Add focus indicators to all buttons

### MEDIUM PRIORITY
5. Add visual indicator (dot/checkmark) to selected albums
6. Increase touch target sizes to 44x44px minimum
7. Add focus-visible polyfill for better browser support

### LOW PRIORITY
8. Add subtle animation to selection changes
9. Consider adding sound feedback for screen reader users
10. Add high contrast mode support

---

## Status

📋 **Audit Complete** - Ready for implementation

The main issues are:
1. **Selected state too subtle** - needs more contrast
2. **Unselected state blends in** - needs differentiation from background
3. **Missing focus indicators** - needs keyboard navigation support

All text contrast ratios are excellent (9.5:1+), but UI component contrast needs improvement to meet WCAG 2.1 AA standards.
