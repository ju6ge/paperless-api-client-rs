# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

The `paperless-ngx` upstream api is subject to changes that are not reflected in the api version or software version number. At least on in any
meaningful way according to semver! 

This changelog is to keep track of changes to this crate and their compatibilty to paperless-ngx api versions

## Unreleased

## 2027-01-02 paperless-api-client 6.3.1

### Fixed
- paperless api spec falsely claimed root_document to as required and non-null, while the live api happily delivers null for the value

## 2026-12-31 paperless-api-client 6.3.0

Sync api client with paperless-ngx v3.6.0 (api v10)

### Added
- new api modules: ocr_templates, release_notes and share_link_bundles
- document operations: merge, merge_as_versions, rotate, edit_pdf,
  remove_password, reprocess, delete and bulk_download endpoints
- document version endpoints: update_version, delete_version and
  update_version_label
- ai suggestions and streaming document chat endpoints
- zone ocr endpoints for a single document and for a selection
- processed mail bulk delete and storage path test endpoints
- typed responses for trash (paginated list, stream and action result),
  profile, remote version and statistics
- oauth callback now takes code, scope and state parameters
- workflow actions gain ai and password fields plus new action types
  (password removal, move to trash, remote ocr, apply ai suggestions)
- workflow triggers gain has-any correspondent, document type and
  storage path filters and a manual trigger type
- saved views gain an icon and structured permissions; mail rules gain
  a stop_processing flag

### Changed
- object permissions are restructured around SetPermissionsRequest and
  PermissionSet
- bulk edit selection requests are reworked
- tasks api is reworked with new task types and a summary endpoint
- application config gains llm, ai and remote ocr settings
- document email is split into single-document email and
  email_documents for a selection; document notes gain a format field
- document list gains multi-value filters plus has_duplicates, text and
  title_search; metadata is now typed and includes barcodes
- mail account imap_port is now required; log retrieve id is a typed
  enum; workflow list gains enabled, id, id__in and trigger_type filters

### Removed
- deprecated `all` field from all paginated list types
- request types and endpoints superseded by the v10 reworks (old task
  types, email_create, bulk_download_create, selection_data_create,
  ProcessedMailRequest, NoteCreateRequestRequest and the pre-v10 bulk
  edit selection types)

## 2026-06-27 paperless-api-client 6.2.0

No new paperles api version sync, keep major version 6, but increase to minor version 2 because introduciton of enums is a breaking change
in regards to the rust client api.

### Added
- introduce enums for all interger select fields

### Fixed
- update all doc tests and get them working

## 2026-05-19 paperless-api-client 6.1.0

Sync api client with paperless version v2.20.15 api version according to openapi-spec 6.0.0 (9)

### Added
- log retrieve api call to include new limit parameter
- add processed_mail api module
- new custom_field type longtext
- tag parent-child relation fields
- workflow api type with new filter keys

### Changed
- changed PostDocmuentRequest field format for custom_field creation

### Removed
- remove share_link (partial-)update api calls
- remove document notes related pageination logic


## 2025-11-09 paperless-api-client 6.0.1
- inital version with patches to make most used api points reliable



