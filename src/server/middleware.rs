// Middleware for logging, CORS, security headers
// CORS is handled via tower-http CorsLayer in static_files.rs
// Security headers are set per-response in static_files.rs
// This module reserved for future middleware (rate limiting, etc.)
