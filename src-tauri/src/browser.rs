//! Browser Manager - Real WebView-based browser with tabs

use std::collections::HashMap;
use std::sync::Arc;

use anyhow::{Context, Result};
use chrono::{DateTime, Local};
use serde::{Deserialize, Serialize};
use tauri::async_runtime::Mutex as AsyncMutex;
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BrowserTab {
    pub id: String,
    pub title: String,
    pub url: String,
    pub favicon: Option<String>,
    pub is_active: bool,
    pub is_loading: bool,
    pub can_go_back: bool,
    pub can_go_forward: bool,
    pub created_at: DateTime<Local>,
    pub last_accessed: DateTime<Local>,
    pub window_label: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BrowserHistoryEntry {
    pub id: String,
    pub title: String,
    pub url: String,
    pub favicon: Option<String>,
    pub visited_at: DateTime<Local>,
    pub visit_count: u32,
    pub typed_count: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BrowserBookmark {
    pub id: String,
    pub title: String,
    pub url: String,
    pub folder: Option<String>,
    pub created_at: DateTime<Local>,
}

pub struct BrowserManager {
    tabs: Arc<AsyncMutex<HashMap<String, BrowserTab>>>,
    history: Arc<AsyncMutex<Vec<BrowserHistoryEntry>>>,
    bookmarks: Arc<AsyncMutex<Vec<BrowserBookmark>>>,
    app_handle: Option<AppHandle>,
    next_window_id: Arc<AsyncMutex<u32>>,
}

impl Default for BrowserManager {
    fn default() -> Self {
        Self::new()
    }
}

impl BrowserManager {
    pub fn new() -> Self {
        Self {
            tabs: Arc::new(AsyncMutex::new(HashMap::new())),
            history: Arc::new(AsyncMutex::new(Vec::new())),
            bookmarks: Arc::new(AsyncMutex::new(Vec::new())),
            app_handle: None,
            next_window_id: Arc::new(AsyncMutex::new(1)),
        }
    }

    pub fn set_app_handle(&mut self, handle: AppHandle) {
        self.app_handle = Some(handle);
    }

    pub async fn create_tab(&self, _window: tauri::Window, url: Option<String>) -> Result<String> {
        let tab_id = Uuid::new_v4().to_string();
        let target_url = url.unwrap_or_else(|| "https://www.google.com".to_string());
        let window_id = {
            let mut next = self.next_window_id.lock().await;
            let id = *next;
            *next += 1;
            id
        };

        let window_label = format!("browser-tab-{}", window_id);

        // Create a new WebviewWindow for the tab
        if let Some(handle) = &self.app_handle {
            let webview = WebviewWindowBuilder::new(
                handle,
                &window_label,
                WebviewUrl::External(target_url.parse().context("Invalid URL")?),
            )
            .title("Nueva pestaña")
            .inner_size(1280.0, 800.0)
            .min_inner_size(800.0, 600.0)
            .resizable(true)
            .decorations(true)
            .transparent(false)
            .center()
            .build()
            .context("Failed to create browser window")?;

            // Inject browser control script
            let _ = webview.eval(include_str!("../resources/browser-inject.js"));
        }

        let tab = BrowserTab {
            id: tab_id.clone(),
            title: "Nueva pestaña".to_string(),
            url: target_url.clone(),
            favicon: None,
            is_active: true,
            is_loading: true,
            can_go_back: false,
            can_go_forward: false,
            created_at: Local::now(),
            last_accessed: Local::now(),
            window_label: window_label.clone(),
        };

        self.tabs.lock().await.insert(tab_id.clone(), tab);

        // Add to history
        self.add_to_history(&tab_id, &target_url, "Nueva pestaña").await;

        Ok(tab_id)
    }

    pub async fn close_tab(&self, tab_id: &str) -> Result<()> {
        let mut tabs = self.tabs.lock().await;
        if let Some(tab) = tabs.remove(tab_id) {
            if let Some(handle) = &self.app_handle {
                if let Some(webview) = handle.get_webview_window(&tab.window_label) {
                    webview.close().ok();
                }
            }
        }
        Ok(())
    }

    pub async fn navigate(&self, tab_id: &str, url: &str) -> Result<()> {
        let mut tabs = self.tabs.lock().await;
        if let Some(tab) = tabs.get_mut(tab_id) {
            tab.url = url.to_string();
            tab.is_loading = true;
            tab.last_accessed = Local::now();

            if let Some(handle) = &self.app_handle {
                if let Some(webview) = handle.get_webview_window(&tab.window_label) {
                    let _ = webview.eval(format!("window.location.href = '{}';", url));
                }
            }

            self.add_to_history(tab_id, url, tab.title.as_str()).await;
        }
        Ok(())
    }

    pub async fn go_back(&self, tab_id: &str) -> Result<()> {
        if let Some(handle) = &self.app_handle {
            let tabs = self.tabs.lock().await;
            if let Some(tab) = tabs.get(tab_id) {
                if let Some(webview) = handle.get_webview_window(&tab.window_label) {
                    let _ = webview.eval("window.history.back();");
                }
            }
        }
        Ok(())
    }

    pub async fn go_forward(&self, tab_id: &str) -> Result<()> {
        if let Some(handle) = &self.app_handle {
            let tabs = self.tabs.lock().await;
            if let Some(tab) = tabs.get(tab_id) {
                if let Some(webview) = handle.get_webview_window(&tab.window_label) {
                    let _ = webview.eval("window.history.forward();");
                }
            }
        }
        Ok(())
    }

    pub async fn reload(&self, tab_id: &str) -> Result<()> {
        if let Some(handle) = &self.app_handle {
            let tabs = self.tabs.lock().await;
            if let Some(tab) = tabs.get(tab_id) {
                if let Some(webview) = handle.get_webview_window(&tab.window_label) {
                    let _ = webview.eval("window.location.reload();");
                }
            }
        }
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    pub async fn update_tab_state(
        &self,
        tab_id: &str,
        title: Option<String>,
        url: Option<String>,
        favicon: Option<String>,
        is_loading: Option<bool>,
        can_go_back: Option<bool>,
        can_go_forward: Option<bool>,
    ) {
        let mut tabs = self.tabs.lock().await;
        if let Some(tab) = tabs.get_mut(tab_id) {
            if let Some(t) = title {
                tab.title = t;
            }
            if let Some(u) = url {
                tab.url = u;
            }
            if let Some(f) = favicon {
                tab.favicon = Some(f);
            }
            if let Some(l) = is_loading {
                tab.is_loading = l;
            }
            if let Some(b) = can_go_back {
                tab.can_go_back = b;
            }
            if let Some(f) = can_go_forward {
                tab.can_go_forward = f;
            }
            tab.last_accessed = Local::now();
        }
    }

    pub async fn list_tabs(&self) -> Vec<BrowserTab> {
        self.tabs.lock().await.values().cloned().collect()
    }

    pub async fn get_tab(&self, tab_id: &str) -> Option<BrowserTab> {
        self.tabs.lock().await.get(tab_id).cloned()
    }

    pub async fn set_active_tab(&self, tab_id: &str) -> Result<()> {
        let mut tabs = self.tabs.lock().await;
        for tab in tabs.values_mut() {
            tab.is_active = tab.id == tab_id;
        }

        // Focus the window
        if let Some(handle) = &self.app_handle {
            if let Some(tab) = tabs.get(tab_id) {
                if let Some(webview) = handle.get_webview_window(&tab.window_label) {
                    webview.set_focus().ok();
                }
            }
        }
        Ok(())
    }

    async fn add_to_history(&self, _tab_id: &str, url: &str, title: &str) {
        let mut history = self.history.lock().await;

        // Check if already exists
        if let Some(entry) = history.iter_mut().find(|e| e.url == url) {
            entry.visit_count += 1;
            entry.visited_at = Local::now();
        } else {
            let entry = BrowserHistoryEntry {
                id: Uuid::new_v4().to_string(),
                title: title.to_string(),
                url: url.to_string(),
                favicon: None,
                visited_at: Local::now(),
                visit_count: 1,
                typed_count: 0,
            };
            history.push(entry);
        }

        // Keep only last 10000 entries
        let len = history.len();
        if len > 10000 {
            history.drain(0..len - 10000);
        }
    }

    pub async fn get_history(&self, limit: usize) -> Vec<BrowserHistoryEntry> {
        let history = self.history.lock().await;
        history.iter().rev().take(limit).cloned().collect()
    }

    pub async fn clear_history(&self) -> Result<()> {
        self.history.lock().await.clear();
        Ok(())
    }

    pub async fn search_history(&self, query: &str, limit: usize) -> Vec<BrowserHistoryEntry> {
        let history = self.history.lock().await;
        let query_lower = query.to_lowercase();
        history
            .iter()
            .rev()
            .filter(|e| {
                e.title.to_lowercase().contains(&query_lower)
                    || e.url.to_lowercase().contains(&query_lower)
            })
            .take(limit)
            .cloned()
            .collect()
    }

    pub async fn get_bookmarks(&self) -> Vec<BrowserBookmark> {
        self.bookmarks.lock().await.clone()
    }

    pub async fn add_bookmark(&self, title: String, url: String) -> Result<()> {
        let mut bookmarks = self.bookmarks.lock().await;
        let bookmark = BrowserBookmark {
            id: Uuid::new_v4().to_string(),
            title,
            url,
            folder: None,
            created_at: Local::now(),
        };
        bookmarks.push(bookmark);
        Ok(())
    }

    pub async fn remove_bookmark(&self, bookmark_id: &str) -> Result<()> {
        let mut bookmarks = self.bookmarks.lock().await;
        bookmarks.retain(|b| b.id != bookmark_id);
        Ok(())
    }

    pub async fn create_bookmark_folder(
        &self,
        _name: String,
        _parent: Option<String>,
    ) -> Result<String> {
        let folder_id = Uuid::new_v4().to_string();
        // Implementation for folder hierarchy
        Ok(folder_id)
    }

    pub async fn import_bookmarks(&self, _html: String) -> Result<usize> {
        // Parse HTML bookmarks file
        let count = 0;
        // ... parsing logic
        Ok(count)
    }

    pub async fn export_bookmarks(&self) -> Result<String> {
        // Generate HTML bookmarks file
        let bookmarks = self.bookmarks.lock().await;
        let mut html = String::new();
        html.push_str("<!DOCTYPE NETSCAPE-Bookmark-file-1>\n");
        html.push_str("<META HTTP-EQUIV=\"Content-Type\" CONTENT=\"text/html; charset=UTF-8\">\n");
        html.push_str("<TITLE>Bookmarks</TITLE>\n");
        html.push_str("<H1>Bookmarks</H1>\n");
        html.push_str("<DL><p>\n");

        for bookmark in bookmarks.iter() {
            html.push_str(&format!(
                "<DT><A HREF=\"{}\" ADD_DATE=\"{}\">{}</A>\n",
                bookmark.url,
                bookmark.created_at.timestamp(),
                bookmark.title
            ));
        }

        html.push_str("</DL><p>\n");
        Ok(html)
    }
}
