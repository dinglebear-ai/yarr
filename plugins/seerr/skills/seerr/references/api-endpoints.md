# Seerr v3.5.2 API endpoints

The canonical [OpenAPI contract](seerr-api.yml) contains parameter and response schemas. The table lists upstream endpoints, not Yarr support or permission guarantees. Use the typed MCP/CLI operations for validated transport and confirmation policy.

| Method | Path | Summary |
|---|---|---|
| POST | `/auth/jellyfin` | Sign in using a Jellyfin username and password |
| POST | `/auth/jellyfin/quickconnect/authenticate` | Authenticate with Quick Connect |
| GET | `/auth/jellyfin/quickconnect/check` | Check Quick Connect authorization status |
| POST | `/auth/jellyfin/quickconnect/initiate` | Initiate Jellyfin Quick Connect |
| POST | `/auth/local` | Sign in using a local account |
| POST | `/auth/logout` | Sign out and clear session cookie |
| GET | `/auth/me` | Get logged-in user |
| POST | `/auth/plex` | Sign in using a Plex token |
| POST | `/auth/reset-password` | Send a reset password email |
| POST | `/auth/reset-password/{guid}` | Reset the password for a user |
| GET | `/backdrops` | Get backdrops of trending items |
| GET | `/blacklist` | Returns blocklisted items |
| POST | `/blacklist` | Add media to blocklist |
| GET | `/blacklist/{tmdbId}` | Get media from blocklist |
| DELETE | `/blacklist/{tmdbId}` | Remove media from blocklist |
| GET | `/blocklist` | Returns blocklisted items |
| POST | `/blocklist` | Add media to blocklist |
| POST | `/blocklist/collection/{collectionId}` | Add collection to blocklist |
| DELETE | `/blocklist/collection/{collectionId}` | Remove collection from blocklist |
| GET | `/blocklist/{tmdbId}` | Get media from blocklist |
| DELETE | `/blocklist/{tmdbId}` | Remove media from blocklist |
| GET | `/certifications/movie` | Get movie certifications |
| GET | `/certifications/tv` | Get TV certifications |
| GET | `/collection/{collectionId}` | Get collection details |
| GET | `/discover/genreslider/movie` | Get genre slider data for movies |
| GET | `/discover/genreslider/tv` | Get genre slider data for TV series |
| GET | `/discover/keyword/{keywordId}/movies` | Get movies from keyword |
| GET | `/discover/movies` | Discover movies |
| GET | `/discover/movies/genre/{genreId}` | Discover movies by genre |
| GET | `/discover/movies/language/{language}` | Discover movies by original language |
| GET | `/discover/movies/studio/{studioId}` | Discover movies by studio |
| GET | `/discover/movies/upcoming` | Upcoming movies |
| GET | `/discover/trending` | Trending movies and TV |
| GET | `/discover/tv` | Discover TV shows |
| GET | `/discover/tv/genre/{genreId}` | Discover TV shows by genre |
| GET | `/discover/tv/language/{language}` | Discover TV shows by original language |
| GET | `/discover/tv/network/{networkId}` | Discover TV shows by network |
| GET | `/discover/tv/upcoming` | Discover Upcoming TV shows |
| GET | `/discover/watchlist` | Get the Plex watchlist. |
| GET | `/genres/movie` | Get list of official TMDB movie genres |
| GET | `/genres/tv` | Get list of official TMDB movie genres |
| GET | `/issue` | Get all issues |
| POST | `/issue` | Create new issue |
| GET | `/issue/count` | Gets issue counts |
| GET | `/issue/{issueId}` | Get issue |
| DELETE | `/issue/{issueId}` | Delete issue |
| POST | `/issue/{issueId}/comment` | Create a comment |
| POST | `/issue/{issueId}/{status}` | Update an issue's status |
| GET | `/issueComment/{commentId}` | Get issue comment |
| PUT | `/issueComment/{commentId}` | Update issue comment |
| DELETE | `/issueComment/{commentId}` | Delete issue comment |
| GET | `/keyword/{keywordId}` | Get keyword |
| GET | `/languages` | Languages supported by TMDB |
| GET | `/media` | Get media |
| DELETE | `/media/{mediaId}` | Delete media item |
| DELETE | `/media/{mediaId}/file` | Delete media file |
| GET | `/media/{mediaId}/watch_data` | Get watch data |
| POST | `/media/{mediaId}/{status}` | Update media status |
| GET | `/movie/{movieId}` | Get movie details |
| GET | `/movie/{movieId}/ratings` | Get movie ratings |
| GET | `/movie/{movieId}/ratingscombined` | Get RT and IMDB movie ratings combined |
| GET | `/movie/{movieId}/recommendations` | Get recommended movies |
| GET | `/movie/{movieId}/similar` | Get similar movies |
| GET | `/network/{networkId}` | Get TV network details |
| GET | `/overrideRule` | Get override rules |
| POST | `/overrideRule` | Create override rule |
| POST | `/overrideRule/advancedRequest` | Advanced override rule request |
| PUT | `/overrideRule/{ruleId}` | Update override rule |
| DELETE | `/overrideRule/{ruleId}` | Delete override rule by ID |
| GET | `/person/{personId}` | Get person details |
| GET | `/person/{personId}/combined_credits` | Get combined credits |
| GET | `/regions` | Regions supported by TMDB |
| GET | `/request` | Get all requests |
| POST | `/request` | Create new request |
| GET | `/request/count` | Gets request counts |
| GET | `/request/{requestId}` | Get MediaRequest |
| PUT | `/request/{requestId}` | Update MediaRequest |
| DELETE | `/request/{requestId}` | Delete request |
| POST | `/request/{requestId}/retry` | Retry failed request |
| POST | `/request/{requestId}/{status}` | Update a request's status |
| GET | `/search` | Search for movies, TV shows, or people |
| GET | `/search/company` | Search for companies |
| GET | `/search/keyword` | Search for keywords |
| GET | `/service/radarr` | Get non-sensitive Radarr server list |
| GET | `/service/radarr/{radarrId}` | Get Radarr server quality profiles and root folders |
| GET | `/service/sonarr` | Get non-sensitive Sonarr server list |
| GET | `/service/sonarr/lookup/{tmdbId}` | Get series from Sonarr |
| GET | `/service/sonarr/{sonarrId}` | Get Sonarr server quality profiles and root folders |
| GET | `/settings/about` | Get server stats |
| GET | `/settings/cache` | Get a list of active caches |
| POST | `/settings/cache/dns/{dnsEntry}/flush` | Flush a specific DNS cache entry |
| POST | `/settings/cache/{cacheId}/flush` | Flush a specific cache |
| GET | `/settings/discover` | Get all discover sliders |
| POST | `/settings/discover` | Batch update all sliders. |
| POST | `/settings/discover/add` | Add a new slider |
| GET | `/settings/discover/reset` | Reset all discover sliders |
| PUT | `/settings/discover/{sliderId}` | Update a single slider |
| DELETE | `/settings/discover/{sliderId}` | Delete slider by ID |
| POST | `/settings/initialize` | Initialize application |
| GET | `/settings/jellyfin` | Get Jellyfin settings |
| POST | `/settings/jellyfin` | Update Jellyfin settings |
| GET | `/settings/jellyfin/library` | Get Jellyfin libraries |
| POST | `/settings/jellyfin/library/sync` | Sync Jellyfin libraries |
| PUT | `/settings/jellyfin/library/{libraryId}` | Update a single Jellyfin library |
| GET | `/settings/jellyfin/sync` | Get status of full Jellyfin library sync |
| POST | `/settings/jellyfin/sync` | Start full Jellyfin library sync |
| GET | `/settings/jellyfin/users` | Get Jellyfin Users |
| GET | `/settings/jobs` | Get scheduled jobs |
| POST | `/settings/jobs/{jobId}/cancel` | Cancel a specific job |
| POST | `/settings/jobs/{jobId}/run` | Invoke a specific job |
| POST | `/settings/jobs/{jobId}/schedule` | Modify job schedule |
| GET | `/settings/logs` | Returns logs |
| GET | `/settings/main` | Get main settings |
| POST | `/settings/main` | Update main settings |
| POST | `/settings/main/regenerate` | Get main settings with newly-generated API key |
| GET | `/settings/metadatas` | Get Metadata settings |
| PUT | `/settings/metadatas` | Update Metadata settings |
| POST | `/settings/metadatas/test` | Test Provider configuration |
| GET | `/settings/network` | Get network settings |
| POST | `/settings/network` | Update network settings |
| GET | `/settings/notifications/discord` | Get Discord notification settings |
| POST | `/settings/notifications/discord` | Update Discord notification settings |
| POST | `/settings/notifications/discord/test` | Test Discord settings |
| GET | `/settings/notifications/email` | Get email notification settings |
| POST | `/settings/notifications/email` | Update email notification settings |
| POST | `/settings/notifications/email/test` | Test email settings |
| GET | `/settings/notifications/gotify` | Get Gotify notification settings |
| POST | `/settings/notifications/gotify` | Update Gotify notification settings |
| POST | `/settings/notifications/gotify/test` | Test Gotify settings |
| GET | `/settings/notifications/ntfy` | Get ntfy.sh notification settings |
| POST | `/settings/notifications/ntfy` | Update ntfy.sh notification settings |
| POST | `/settings/notifications/ntfy/test` | Test ntfy.sh settings |
| GET | `/settings/notifications/pushbullet` | Get Pushbullet notification settings |
| POST | `/settings/notifications/pushbullet` | Update Pushbullet notification settings |
| POST | `/settings/notifications/pushbullet/test` | Test Pushbullet settings |
| GET | `/settings/notifications/pushover` | Get Pushover notification settings |
| POST | `/settings/notifications/pushover` | Update Pushover notification settings |
| GET | `/settings/notifications/pushover/sounds` | Get Pushover sounds |
| POST | `/settings/notifications/pushover/test` | Test Pushover settings |
| GET | `/settings/notifications/slack` | Get Slack notification settings |
| POST | `/settings/notifications/slack` | Update Slack notification settings |
| POST | `/settings/notifications/slack/test` | Test Slack settings |
| GET | `/settings/notifications/telegram` | Get Telegram notification settings |
| POST | `/settings/notifications/telegram` | Update Telegram notification settings |
| POST | `/settings/notifications/telegram/test` | Test Telegram settings |
| GET | `/settings/notifications/webhook` | Get webhook notification settings |
| POST | `/settings/notifications/webhook` | Update webhook notification settings |
| POST | `/settings/notifications/webhook/test` | Test webhook settings |
| GET | `/settings/notifications/webpush` | Get Web Push notification settings |
| POST | `/settings/notifications/webpush` | Update Web Push notification settings |
| POST | `/settings/notifications/webpush/test` | Test Web Push settings |
| GET | `/settings/plex` | Get Plex settings |
| POST | `/settings/plex` | Update Plex settings |
| GET | `/settings/plex/devices/servers` | Gets the user's available Plex servers |
| GET | `/settings/plex/library` | Get Plex libraries |
| POST | `/settings/plex/library/sync` | Sync Plex libraries |
| PUT | `/settings/plex/library/{libraryId}` | Update a single Plex library |
| GET | `/settings/plex/sync` | Get status of full Plex library scan |
| POST | `/settings/plex/sync` | Start full Plex library scan |
| GET | `/settings/plex/users` | Get Plex users |
| GET | `/settings/public` | Get public settings |
| GET | `/settings/radarr` | Get Radarr settings |
| POST | `/settings/radarr` | Create Radarr instance |
| POST | `/settings/radarr/test` | Test Radarr configuration |
| PUT | `/settings/radarr/{radarrId}` | Update Radarr instance |
| DELETE | `/settings/radarr/{radarrId}` | Delete Radarr instance |
| GET | `/settings/radarr/{radarrId}/profiles` | Get available Radarr profiles |
| GET | `/settings/sonarr` | Get Sonarr settings |
| POST | `/settings/sonarr` | Create Sonarr instance |
| POST | `/settings/sonarr/test` | Test Sonarr configuration |
| PUT | `/settings/sonarr/{sonarrId}` | Update Sonarr instance |
| DELETE | `/settings/sonarr/{sonarrId}` | Delete Sonarr instance |
| GET | `/settings/tautulli` | Get Tautulli settings |
| POST | `/settings/tautulli` | Update Tautulli settings |
| GET | `/status` | Get Seerr status |
| GET | `/status/appdata` | Get application data volume status |
| GET | `/studio/{studioId}` | Get movie studio details |
| GET | `/tv/{tvId}` | Get TV details |
| GET | `/tv/{tvId}/ratings` | Get TV ratings |
| GET | `/tv/{tvId}/recommendations` | Get recommended TV series |
| GET | `/tv/{tvId}/season/{seasonNumber}` | Get season details and episode list |
| GET | `/tv/{tvId}/similar` | Get similar TV series |
| GET | `/user` | Get all users |
| POST | `/user` | Create new user |
| PUT | `/user` | Update batch of users |
| POST | `/user/import-from-jellyfin` | Import all users from Jellyfin |
| POST | `/user/import-from-plex` | Import all users from Plex |
| GET | `/user/jellyfin/{jellyfinUserId}` | Get user by Jellyfin user ID |
| POST | `/user/registerPushSubscription` | Register a web push /user/registerPushSubscription |
| GET | `/user/{userId}` | Get user by ID |
| PUT | `/user/{userId}` | Update a user by user ID |
| DELETE | `/user/{userId}` | Delete user by ID |
| GET | `/user/{userId}/pushSubscription/{endpoint}` | Get web push notification settings for a user |
| DELETE | `/user/{userId}/pushSubscription/{endpoint}` | Delete user push subscription by key |
| GET | `/user/{userId}/pushSubscriptions` | Get all web push notification settings for a user |
| GET | `/user/{userId}/quota` | Get quotas for a specific user |
| GET | `/user/{userId}/requests` | Get requests for a specific user |
| POST | `/user/{userId}/settings/linked-accounts/jellyfin` | Link the provided Jellyfin account to the current user |
| DELETE | `/user/{userId}/settings/linked-accounts/jellyfin` | Remove the linked Jellyfin account for a user |
| POST | `/user/{userId}/settings/linked-accounts/jellyfin/quickconnect` | Link Jellyfin/Emby account with Quick Connect |
| POST | `/user/{userId}/settings/linked-accounts/plex` | Link the provided Plex account to the current user |
| DELETE | `/user/{userId}/settings/linked-accounts/plex` | Remove the linked Plex account for a user |
| GET | `/user/{userId}/settings/main` | Get general settings for a user |
| POST | `/user/{userId}/settings/main` | Update general settings for a user |
| GET | `/user/{userId}/settings/notifications` | Get notification settings for a user |
| POST | `/user/{userId}/settings/notifications` | Update notification settings for a user |
| GET | `/user/{userId}/settings/password` | Get password page informatiom |
| POST | `/user/{userId}/settings/password` | Update password for a user |
| GET | `/user/{userId}/settings/permissions` | Get permission settings for a user |
| POST | `/user/{userId}/settings/permissions` | Update permission settings for a user |
| GET | `/user/{userId}/watch_data` | Get watch data |
| GET | `/user/{userId}/watchlist` | Get the Plex watchlist for a specific user |
| POST | `/watchlist` | Add media to watchlist |
| DELETE | `/watchlist/{tmdbId}` | Delete watchlist item |
| GET | `/watchproviders/movies` | Get watch provider movies |
| GET | `/watchproviders/regions` | Get watch provider regions |
| GET | `/watchproviders/tv` | Get watch provider series |
