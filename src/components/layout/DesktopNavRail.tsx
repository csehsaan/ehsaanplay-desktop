import React from 'react';
import { ActiveTab } from '../../types/movie';
import { Film, Bookmark, Layers, Settings, Search, Sparkles } from 'lucide-react';

interface DesktopNavRailProps {
  activeTab: ActiveTab;
  onSelectTab: (tab: ActiveTab) => void;
  onOpenSearch: () => void;
  onRandomPick: () => void;
  watchlistCount?: number;
  listsCount?: number;
}

export const DesktopNavRail: React.FC<DesktopNavRailProps> = ({
  activeTab,
  onSelectTab,
  onOpenSearch,
  onRandomPick,
  watchlistCount = 0,
  listsCount = 0,
}) => {
  const navItems: {
    id: ActiveTab;
    label: string;
    icon: React.FC<{ className?: string }>;
    badge?: number;
  }[] = [
    { id: 'home', label: 'Home', icon: Film },
    { id: 'watchlist', label: 'Watchlist', icon: Bookmark, badge: watchlistCount > 0 ? watchlistCount : undefined },
    { id: 'lists', label: 'Lists', icon: Layers, badge: listsCount > 0 ? listsCount : undefined },
    { id: 'settings', label: 'Settings', icon: Settings },
  ];

  return (
    <aside
      aria-label="Primary navigation"
      className="hidden lg:flex fixed left-0 top-0 bottom-0 z-40 w-[84px] flex-col items-center justify-between py-5 border-r select-none"
      style={{
        backgroundColor: 'var(--bg-surface)',
        borderColor: 'var(--border-subtle)',
      }}
    >
      {/* Top: Brand Mark + Expressive Search FAB */}
      <div className="flex flex-col items-center gap-4 w-full">
        <button
          onClick={() => onSelectTab('home')}
          className="w-11 h-11 rounded-[16px] overflow-hidden shadow-sm transition-transform duration-200 hover:scale-105 active:scale-95 cursor-pointer"
          title="Ehsaanplay"
          aria-label="Ehsaanplay Home"
        >
          <img
            src="/app-icon.png"
            alt="Ehsaanplay"
            className="w-full h-full object-cover"
          />
        </button>

        <button
          onClick={onOpenSearch}
          className="w-12 h-12 rounded-[18px] flex items-center justify-center transition-all duration-200 hover:scale-105 active:scale-95 shadow-sm cursor-pointer"
          style={{
            backgroundColor: 'var(--accent-secondary)',
            color: 'var(--accent-secondary-text)',
          }}
          title="Search titles (Ctrl+K)"
          aria-label="Search"
        >
          <Search className="w-5 h-5" />
        </button>
      </div>

      {/* Center: M3 Expressive Rail Destinations */}
      <nav className="flex flex-col items-center gap-2 w-full px-2">
        {navItems.map((item) => {
          const Icon = item.icon;
          const isActive = activeTab === item.id;
          return (
            <button
              key={item.id}
              onClick={() => onSelectTab(item.id)}
              className="group relative flex flex-col items-center justify-center w-full py-1.5 gap-1 cursor-pointer focus:outline-none"
              aria-current={isActive ? 'page' : undefined}
              title={item.label}
            >
              <div
                className="relative w-14 h-8 rounded-full flex items-center justify-center transition-all duration-200 group-hover:scale-105 active:scale-95"
                style={{
                  backgroundColor: isActive ? 'var(--accent-primary)' : 'transparent',
                  color: isActive ? 'var(--text-nav-active)' : 'var(--text-secondary)',
                }}
              >
                <Icon className="w-[18px] h-[18px]" />
                {item.badge !== undefined && (
                  <span
                    className="absolute -top-1 -right-1 min-w-[16px] h-4 px-1 rounded-full text-[9px] font-extrabold flex items-center justify-center leading-none"
                    style={{
                      backgroundColor: isActive ? 'var(--accent-secondary)' : 'var(--bg-surface-elevated)',
                      color: isActive ? 'var(--accent-secondary-text)' : 'var(--text-primary)',
                    }}
                  >
                    {item.badge > 99 ? '99+' : item.badge}
                  </span>
                )}
              </div>
              <span
                className="text-[11px] font-bold tracking-tight transition-colors duration-200 leading-none"
                style={{
                  color: isActive ? 'var(--text-primary)' : 'var(--text-secondary)',
                }}
              >
                {item.label}
              </span>
            </button>
          );
        })}
      </nav>

      {/* Bottom: Random Pick Quick Action */}
      <div className="flex flex-col items-center gap-3 w-full">
        <button
          onClick={onRandomPick}
          className="w-11 h-11 rounded-full flex items-center justify-center border transition-all duration-200 hover:scale-105 active:scale-95 cursor-pointer"
          style={{
            backgroundColor: 'var(--bg-surface-elevated)',
            borderColor: 'var(--border-subtle)',
            color: 'var(--text-primary)',
          }}
          title="Pick a random title"
          aria-label="Random Pick"
        >
          <Sparkles className="w-4 h-4" />
        </button>
      </div>
    </aside>
  );
};
