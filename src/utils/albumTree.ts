import { Album } from '../types';

export interface AlbumNode {
  album: Album;
  children: AlbumNode[];
  depth: number;
}

/**
 * Builds a hierarchical tree structure from a flat list of albums
 * @param albums Flat list of albums with parent_id relationships
 * @returns Array of root-level album nodes with nested children
 */
export function buildAlbumTree(albums: Album[]): AlbumNode[] {
  // Create a map for quick lookup
  const albumMap = new Map<string, AlbumNode>();
  
  // Initialize all nodes
  albums.forEach(album => {
    albumMap.set(album.id, {
      album,
      children: [],
      depth: 0,
    });
  });
  
  // Build tree structure
  const rootNodes: AlbumNode[] = [];
  
  albums.forEach(album => {
    const node = albumMap.get(album.id)!;
    
    if (album.parent_id) {
      // This album has a parent - add it as a child
      const parentNode = albumMap.get(album.parent_id);
      if (parentNode) {
        parentNode.children.push(node);
        node.depth = parentNode.depth + 1;
      } else {
        // Parent not found - treat as root
        rootNodes.push(node);
      }
    } else {
      // No parent - this is a root node
      rootNodes.push(node);
    }
  });
  
  // Sort children alphabetically at each level
  const sortChildren = (node: AlbumNode) => {
    node.children.sort((a, b) => a.album.name.localeCompare(b.album.name));
    node.children.forEach(sortChildren);
  };
  
  rootNodes.forEach(sortChildren);
  rootNodes.sort((a, b) => a.album.name.localeCompare(b.album.name));
  
  return rootNodes;
}

/**
 * Gets all child album IDs (recursive)
 */
export function getChildAlbumIds(albumId: string, albums: Album[]): string[] {
  const childIds: string[] = [];
  
  const findChildren = (parentId: string) => {
    albums.forEach(album => {
      if (album.parent_id === parentId) {
        childIds.push(album.id);
        findChildren(album.id); // Recursive
      }
    });
  };
  
  findChildren(albumId);
  return childIds;
}

/**
 * Gets the parent album
 */
export function getParentAlbum(albumId: string, albums: Album[]): Album | null {
  const album = albums.find(a => a.id === albumId);
  if (!album || !album.parent_id) return null;
  
  return albums.find(a => a.id === album.parent_id) || null;
}
