# Implementation Plan - Google Drive Backup MVP

## Phase 1: Google Drive OAuth2 Setup

- [x] 1. Set up Google Drive API credentials


  - Create Google Cloud project
  - Enable Google Drive API
  - Create OAuth2 credentials (Desktop app)
  - Configure OAuth consent screen
  - Add test users for development
  - Document client ID and secret setup
  - _Requirements: 1.1, 1.2_




- [ ] 2. Add required Rust dependencies
  - Add `oauth2` crate for OAuth2 flow
  - Add `reqwest` crate for HTTP requests
  - Add `tokio` for async runtime
  - Add `serde` and `serde_json` for JSON handling
  - Add `keyring` crate for secure token storage
  - Add `url` crate for URL handling
  - Test dependencies compile
  - _Requirements: 1.2, 5.2_

## Phase 2: OAuth2 Authentication Flow

- [x] 3. Implement OAuth2 client module


  - Create `oauth2_client.rs` module
  - Implement OAuth2 client initialization
  - Generate authorization URL with required scopes
  - Implement local callback server (localhost:8080)
  - Exchange authorization code for tokens
  - Store access and refresh tokens
  - _Requirements: 1.2, 1.3_

- [x] 4. Implement token storage


  - Create `token_storage.rs` module
  - Store tokens in OS keychain using `keyring` crate
  - Implement `store_tokens(access, refresh)` function
  - Implement `load_tokens()` function
  - Implement `clear_tokens()` function
  - Test on Windows, macOS, and Linux
  - _Requirements: 1.3, 5.2, 5.3_

- [x] 5. Implement token refresh logic

  - Detect expired access tokens
  - Automatically refresh using refresh token
  - Update stored tokens after refresh
  - Handle refresh token expiration
  - Prompt user to re-authenticate if needed
  - _Requirements: 5.3_

## Phase 3: Google Drive API Client

- [x] 6. Create Google Drive client module


  - Create `google_drive_client.rs` module
  - Implement `GoogleDriveClient` struct
  - Add methods: `new()`, `authenticate()`, `is_authenticated()`
  - Implement API request helper with token injection
  - Handle API errors gracefully
  - Additional methods implemented: `upload()`, `download()`, `list_files()`, `delete()`, `create_folder()`, `find_folder()`
  - Automatic token refresh on 401 errors
  - _Requirements: 1.1, 1.4_

- [x] 7. Implement folder management

  - Implemented `create_folder(folder_name, parent_id)` method
  - Implemented `find_folder(folder_name)` method to check if folder exists
  - Returns folder ID for future uploads
  - Handles folder creation errors with retry logic
  - _Requirements: 3.1_


- [x] 8. Implement file upload
  - Implemented `upload(local_path, folder_id)` method
  - Uses multipart upload for files
  - Returns file ID after successful upload
  - Handles upload errors with retry logic and token refresh
  - Note: Resumable uploads for large files can be added as enhancement
  - _Requirements: 3.3, 8.3_

- [x] 9. Implement file listing

  - Implemented `list_files(folder_id)` method
  - Parses file metadata (id, name, mimeType, size, modifiedTime)
  - Handles pagination for large file lists automatically
  - Filters by folder ID
  - _Requirements: 7.1_

- [x] 10. Implement file download

  - Implemented `download(file_id, local_path)` method
  - Streams file content to disk
  - Handles download errors with retry logic
  - Note: Download integrity verification can be added as enhancement
  - _Requirements: 7.2, 7.3_

- [x] 11. Implement file deletion

  - Implemented `delete(file_id)` method
  - Handles deletion errors with retry logic
  - Returns success confirmation
  - _Requirements: 1.5_

## Phase 4: Backup Manager

- [x] 12. Create backup manager module


  - Create `backup_manager.rs` module
  - Implement `BackupManager` struct
  - Initialize with `GoogleDriveClient`
  - Track backup state (connected, backing up, paused)
  - _Requirements: 3.3, 4.1_

- [x] 13. Implement backup queue


  - Create `BackupQueue` struct
  - Add photos to queue (path, size, modified_time)
  - Persist queue to disk for resume capability
  - Load queue on app restart
  - Remove items after successful backup
  - _Requirements: 3.1, 3.2, 3.5_

- [x] 14. Implement backup worker
  - Create background async worker
  - Process queue items one at a time
  - Upload files to Google Drive
  - Track upload progress
  - Emit progress events to frontend
  - Handle errors with exponential backoff retry
  - _Requirements: 3.3, 3.4, 4.1, 8.3_

- [ ] 15. Implement incremental backup detection
  - Track last backup time per photo
  - Detect new photos added to library
  - Detect modified photos (compare modified_time)
  - Add new/modified photos to backup queue
  - Store backup metadata in database
  - _Requirements: 3.1, 3.2_

## Phase 5: Bandwidth Management

- [ ] 16. Implement bandwidth limiter
  - Create `bandwidth_limiter.rs` module
  - Implement token bucket algorithm
  - Configure upload speed limit (MB/s)
  - Apply throttling during uploads
  - _Requirements: 6.1, 6.2_

- [ ] 17. Implement metered connection detection
  - Detect metered network connections (Windows/macOS/Linux)
  - Pause backups automatically on metered connections
  - Resume when connection changes to unmetered
  - Allow manual override
  - _Requirements: 6.3, 6.4_

## Phase 6: Tauri Commands

- [x] 18. Create backup commands module



  - Create `commands/backup_commands.rs`
  - Implement `start_google_drive_auth()` command
  - Implement `complete_google_drive_auth(code)` command
  - Implement `disconnect_google_drive()` command
  - Implement `get_backup_status()` command
  - Implement `start_backup()` command
  - Implement `pause_backup()` command
  - Implement `resume_backup()` command
  - Register all commands in `main.rs`
  - _Requirements: 1.2, 1.3, 1.5, 3.3, 4.1, 6.5_

- [ ] 19. Implement progress events
  - Emit `backup-progress` event with current file and percentage
  - Emit `backup-complete` event when queue is empty
  - Emit `backup-error` event on failures
  - Emit `backup-status-changed` event on state changes
  - _Requirements: 4.1, 4.4_

## Phase 7: Frontend Components

- [x] 20. Create CloudBackupSettings component



  - Create `src/components/backup/CloudBackupSettings.tsx`
  - Add "Connect Google Drive" button
  - Show connection status (connected/disconnected)
  - Display Google account email when connected
  - Add "Disconnect" button
  - Show backup configuration options
  - _Requirements: 1.1, 1.2, 1.5_

- [x] 21. Implement OAuth flow in frontend
  - Handle "Connect" button click
  - Call `start_google_drive_auth()` command
  - Open OAuth URL in system browser
  - Listen for OAuth callback
  - Call `complete_google_drive_auth(code)` command
  - Show success/error messages
  - _Requirements: 1.2, 1.3, 1.4_

- [x] 22. Create BackupStatus component
  - Create `src/components/backup/BackupStatus.tsx`
  - Display backup progress bar
  - Show "X of Y photos backed up"
  - Show current file being uploaded
  - Display storage used in Google Drive
  - Show last backup time
  - Display errors with retry button
  - _Requirements: 4.1, 4.2, 4.3, 4.4, 4.5_

- [ ] 23. Create backup configuration UI
  - Add folder selection for backup scope
  - Add max file size limit input
  - Add file type exclusion checkboxes
  - Add bandwidth limit slider
  - Add "Pause on metered connection" toggle
  - Add "Auto backup" toggle
  - Save configuration to backend
  - _Requirements: 2.1, 2.2, 2.3, 2.4, 6.1, 6.3_

- [ ] 24. Integrate backup controls in Settings
  - Add "Cloud Backup" tab to Settings
  - Include CloudBackupSettings component
  - Include BackupStatus component
  - Add "Start Backup" / "Pause Backup" buttons
  - Show backup queue count
  - _Requirements: 1.1, 3.3, 4.1_

## Phase 8: Restore Functionality

- [ ] 25. Implement restore command
  - Create `restore_photos(file_ids)` command
  - Download selected files from Google Drive
  - Save to temporary location
  - Add to photo library index
  - Emit restore progress events
  - _Requirements: 7.1, 7.2, 7.3, 7.4_

- [ ] 26. Create RestoreDialog component
  - Create `src/components/backup/RestoreDialog.tsx`
  - List available backups from Google Drive
  - Show file names, sizes, and dates
  - Allow multi-select for restore
  - Show restore progress
  - Handle restore errors
  - _Requirements: 7.1, 7.2, 7.3, 7.5_

## Phase 9: Metadata Backup

- [ ] 27. Implement metadata export
  - Export album definitions to JSON
  - Export EXIF metadata
  - Export face tags and person info
  - Create metadata bundle file
  - Upload metadata alongside photos
  - _Requirements: 9.1, 9.2, 9.3_

- [ ] 28. Implement metadata restore
  - Download metadata bundle
  - Parse JSON metadata
  - Restore album definitions
  - Restore face tags
  - Restore person information
  - _Requirements: 9.4, 9.5_

## Phase 10: Error Handling & Edge Cases

- [ ] 29. Handle authentication errors
  - Detect expired OAuth tokens
  - Prompt user to re-authenticate
  - Handle invalid credentials
  - Show clear error messages
  - _Requirements: 1.4, 5.3_

- [ ] 30. Handle quota exceeded
  - Detect Google Drive quota errors
  - Pause backup automatically
  - Notify user with clear message
  - Show storage usage in UI
  - _Requirements: 8.4_

- [ ] 31. Handle network errors
  - Detect network interruptions
  - Pause backup automatically
  - Resume when connection restored
  - Retry failed uploads
  - _Requirements: 8.1, 8.2, 8.5_

- [ ] 32. Handle concurrent operations
  - Prevent multiple simultaneous backups
  - Queue backup requests
  - Handle app close during backup
  - Resume on app restart
  - _Requirements: 3.5_

## Phase 11: Testing & Polish

- [ ]* 33. Write unit tests
  - Test OAuth2 flow (mocked)
  - Test token storage/retrieval
  - Test Google Drive API calls (mocked)
  - Test backup queue management
  - Test bandwidth limiting
  - _Requirements: All_

- [ ]* 34. Write integration tests
  - Test full OAuth flow (manual)
  - Test backup workflow with real Google Drive
  - Test restore workflow
  - Test incremental backup
  - Test token refresh
  - _Requirements: All_

- [ ] 35. Performance testing
  - Test with 100 photos
  - Test with 1,000 photos
  - Test with 10,000 photos
  - Verify bandwidth limiting works
  - Verify memory usage is reasonable
  - _Requirements: 6.1, 6.2_

- [ ] 36. Final polish
  - Add loading states to all UI components
  - Improve error messages
  - Add tooltips and help text
  - Test on Windows, macOS, and Linux
  - Update documentation
  - _Requirements: All_

