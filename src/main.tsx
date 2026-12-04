import React from 'react';
import { createRoot } from 'react-dom/client';
import { Desktop } from './components/Desktop';
import { Toaster } from './components/Toaster';
import './styles/globals.css';

// Initialize Tauri API
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';

// Global error handler
window.addEventListener('error', (event) => {
  console.error('Global error:', event.error);
});

window.addEventListener('unhandledrejection', (event) => {
  console.error('Unhandled rejection:', event.reason);
});

// App initialization
async function initApp() {
  try {
    // Load configuration
    await invoke('config_get').catch(() => {});
    
    // Set up global event listeners
    await listen('terminal-output', (event) => {
      // Handle terminal output events
      window.dispatchEvent(new CustomEvent('terminal-output', { detail: event.payload }));
    });
    
    await listen('terminal-closed', (event) => {
      window.dispatchEvent(new CustomEvent('terminal-closed', { detail: event.payload }));
    });
    
    console.log('MKS Desktop Ultimate initialized');
  } catch (error) {
    console.error('Failed to initialize app:', error);
  }
}

initApp();

// Render the app
const container = document.getElementById('root');
if (container) {
  const root = createRoot(container);
  root.render(
    <React.StrictMode>
      <Desktop />
      <Toaster />
    </React.StrictMode>
  );
}