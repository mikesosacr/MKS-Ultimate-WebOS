// Browser Injection Script - Injected into WebView for enhanced functionality

(function() {
  'use strict';

  // Communicate with Tauri backend
  const sendToBackend = (event, data) => {
    if (window.__TAURI_INTERNALS__) {
      window.__TAURI_INTERNALS__.postMessage({ event, data });
    } else {
      window.postMessage({ event, data }, '*');
    }
  };

  // Track navigation
  let lastUrl = window.location.href;
  const observer = new MutationObserver(() => {
    if (window.location.href !== lastUrl) {
      lastUrl = window.location.href;
      sendToBackend('browser-navigate', { url: lastUrl, title: document.title });
    }
  });

  observer.observe(document, { subtree: true, childList: true });

  // Listen for title changes
  const titleObserver = new MutationObserver(() => {
    sendToBackend('browser-title-changed', { title: document.title });
  });

  titleObserver.observe(document.querySelector('title') || document.head, { childList: true });

  // Listen for load events
  window.addEventListener('load', () => {
    sendToBackend('browser-load-end', { url: window.location.href, title: document.title });
  });

  window.addEventListener('beforeunload', () => {
    sendToBackend('browser-load-start', { url: window.location.href });
  });

  // Inject favicon detection
  const faviconObserver = new MutationObserver(() => {
    const favicon = document.querySelector('link[rel="icon"], link[rel="shortcut icon"]');
    if (favicon) {
      sendToBackend('browser-favicon', { href: favicon.href });
    }
  });

  faviconObserver.observe(document.head, { childList: true, subtree: true });

  // Console capture
  const originalConsole = { log: console.log, error: console.error, warn: console.warn, info: console.info };
  ['log', 'error', 'warn', 'info'].forEach(level => {
    console[level] = (...args) => {
      originalConsole[level](...args);
      sendToBackend('browser-console', { level, args: args.map(a => typeof a === 'object' ? JSON.stringify(a) : String(a)) });
    };
  });

  // Error capture
  window.addEventListener('error', (event) => {
    sendToBackend('browser-error', { 
      message: event.message, 
      filename: event.filename, 
      lineno: event.lineno, 
      colno: event.colno,
      stack: event.error?.stack 
    });
  });

  window.addEventListener('unhandledrejection', (event) => {
    sendToBackend('browser-error', { 
      message: 'Unhandled Promise Rejection: ' + event.reason,
      stack: event.reason?.stack 
    });
  });

  // Expose API for Tauri to call
  window.__MKS_BROWSER__ = {
    navigate: (url) => { window.location.href = url; },
    reload: () => { window.location.reload(); },
    goBack: () => { window.history.back(); },
    goForward: () => { window.history.forward(); },
    executeScript: (script) => { return eval(script); },
    getTitle: () => document.title,
    getUrl: () => window.location.href,
  };

  // Notify backend that injection is complete
  sendToBackend('browser-injected', { url: window.location.href, title: document.title });

})();