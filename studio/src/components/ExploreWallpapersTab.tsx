import React, { useEffect, useMemo, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { Search } from 'lucide-react';
import {
  DEMO_EXPLORE_WALLPAPERS,
  formatBytesCompact,
  getSupabase,
  isCloudConfigured,
  type CloudWallpaper,
  type WallpaperCategory,
} from '../lib/cloudCatalog';
import { isTauriRuntime } from '../lib/tauriBridge';
import { ActionButton } from './SettingRow';
import { useDropStore } from '../store/useDropStore';

const CATEGORIES: ('all' | WallpaperCategory)[] = [
  'all',
  'minimal',
  'anime',
  'monochrome',
  'abstract',
  'nature',
  'cyber',
  'scifi',
];

type SourceFilter = 'all' | 'official' | 'community' | 'video' | 'image' | 'dark' | 'light';
type SortMode = 'featured' | 'newest' | 'downloads';

const DEMO_GRADIENTS: Record<string, string> = {
  'obsidian-katana': 'radial-gradient(80% 90% at 65% 30%, rgba(167,139,250,0.22), #09090D 75%)',
  'milk-paper': 'linear-gradient(135deg, #F8F8F5 0%, #E7E7E2 60%, #D9D9D3 100%)',
  'tokyo-rain': 'linear-gradient(160deg, #101627 0%, #090B14 55%, #1E293B 100%)',
  'alpine-fog': 'linear-gradient(180deg, #272B35 0%, #111319 65%, #090A0D 100%)',
};

export const ExploreWallpapersTab: React.FC = () => {
  const applyLocalMediaWallpaper = useDropStore((s) => s.applyLocalMediaWallpaper);
  const showToast = useDropStore((s) => s.showToast);

  const [items, setItems] = useState<CloudWallpaper[]>(DEMO_EXPLORE_WALLPAPERS);
  const [loading, setLoading] = useState(false);
  const [query, setQuery] = useState('');
  const [source, setSource] = useState<SourceFilter>('all');
  const [category, setCategory] = useState<'all' | WallpaperCategory>('all');
  const [sort, setSort] = useState<SortMode>('featured');
  const [progress, setProgress] = useState<Record<string, number>>({});
  const [installedSlugs, setInstalledSlugs] = useState<Record<string, string>>({});
  const [hoveredId, setHoveredId] = useState<string | null>(null);

  useEffect(() => {
    const sb = getSupabase();
    if (!sb) return;
    setLoading(true);
    void (async () => {
      try {
        const { data, error } = await sb
          .from('wallpapers')
          .select('*')
          .eq('status', 'published')
          .order('created_at', { ascending: false })
          .limit(120);
        if (!error && Array.isArray(data)) {
          setItems(data as CloudWallpaper[]);
        }
      } finally {
        setLoading(false);
      }
    })();
  }, []);

  useEffect(() => {
    if (!isTauriRuntime()) return;
    let unlisten: (() => void) | undefined;
    void listen<{ slug: string; pct: number }>('cloud-download-progress', (ev) => {
      setProgress((prev) => ({ ...prev, [ev.payload.slug]: ev.payload.pct }));
    }).then((fn) => {
      unlisten = fn;
    });
    return () => {
      unlisten?.();
    };
  }, []);

  const filtered = useMemo(() => {
    const q = query.trim().toLowerCase();
    const list = items.filter((wp) => {
      if (category !== 'all' && wp.category !== category) return false;
      if (source === 'official' && !wp.is_official) return false;
      if (source === 'community' && wp.is_official) return false;
      if (source === 'video' && wp.media_kind !== 'video') return false;
      if (source === 'image' && wp.media_kind !== 'image') return false;
      if (source === 'dark' && wp.tone !== 'dark') return false;
      if (source === 'light' && wp.tone !== 'light') return false;
      if (q) {
        const hay = `${wp.title} ${wp.creator_name} ${wp.category} ${wp.tags.join(' ')}`.toLowerCase();
        if (!hay.includes(q)) return false;
      }
      return true;
    });
    return [...list].sort((a, b) => {
      if (sort === 'featured') {
        if (a.featured !== b.featured) return a.featured ? -1 : 1;
        return b.downloads - a.downloads;
      }
      if (sort === 'downloads') return b.downloads - a.downloads;
      return b.created_at.localeCompare(a.created_at);
    });
  }, [items, query, source, category, sort]);

  const handleDownloadAndApply = async (wp: CloudWallpaper) => {
    if (!wp.file_url) {
      showToast('Demo preview — connect Supabase + R2 in studio/.env to download live wallpapers');
      return;
    }
    if (!isTauriRuntime()) {
      showToast('Open Drop Studio desktop app to download and apply wallpapers');
      return;
    }
    const existing = installedSlugs[wp.slug];
    if (existing) {
      await applyLocalMediaWallpaper(existing);
      showToast(`Applied ${wp.title}`);
      return;
    }
    try {
      setProgress((prev) => ({ ...prev, [wp.slug]: 1 }));
      const ext = wp.file_url.split('.').pop()?.split('?')[0] ?? (wp.media_kind === 'video' ? 'mp4' : 'jpg');
      const localPath = await invoke<string>('download_cloud_wallpaper', {
        url: wp.file_url,
        slug: wp.slug,
        expectedSha256: wp.sha256 || null,
        ext,
      });
      setInstalledSlugs((prev) => ({ ...prev, [wp.slug]: localPath }));
      await applyLocalMediaWallpaper(localPath);
      const sb = getSupabase();
      if (sb) {
        void sb.rpc('increment_wallpaper_download', { wp_id: wp.id });
      }
      showToast(`Downloaded & applied ${wp.title}`);
    } catch (err) {
      showToast(`Download failed: ${String(err)}`);
    } finally {
      setProgress((prev) => {
        const next = { ...prev };
        delete next[wp.slug];
        return next;
      });
    }
  };

  return (
    <div className="space-y-4">
      {!isCloudConfigured && (
        <p className="text-body text-mute">
          These are samples. Real wallpapers appear once Supabase and R2 are set up in{' '}
          <code className="text-caption text-ink">studio/.env</code>.
        </p>
      )}

      {/* Search + Sort */}
      <div className="flex flex-wrap items-center gap-2">
        <div className="relative flex-1 min-w-[200px]">
          <Search className="pointer-events-none absolute top-1/2 left-4 h-3.5 w-3.5 -translate-y-1/2 text-mute" />
          <input
            type="text"
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            placeholder="Search wallpapers"
            className="w-full rounded-full border border-edge bg-paper h-10 pr-4 pl-10 text-body text-ink focus:border-ink"
          />
        </div>
        <select
          value={sort}
          onChange={(e) => setSort(e.target.value as SortMode)}
          className="rounded-full border border-edge bg-paper px-3 h-10 text-body text-ink"
        >
          <option value="featured">Featured</option>
          <option value="newest">Newest</option>
          <option value="downloads">Most downloaded</option>
        </select>
      </div>

      {/* Filter Pills */}
      <div className="flex flex-wrap items-center gap-1.5">
        {(
          [
            ['all', 'All'],
            ['official', 'By Drop'],
            ['community', 'Community'],
            ['video', 'Animated'],
            ['image', 'Static'],
            ['dark', 'Dark'],
            ['light', 'Light'],
          ] as [SourceFilter, string][]
        ).map(([val, label]) => (
          <button
            key={val}
            type="button"
            onClick={() => setSource(val)}
            className={`rounded-full border h-9 px-3.5 text-body transition ${
              source === val
                ? 'border-ink bg-ink font-medium text-paper'
                : 'border-line bg-paper text-mute hover:text-ink'
            }`}
          >
            {label}
          </button>
        ))}
      </div>

      {/* Category Chips */}
      <div className="flex flex-wrap items-center gap-1.5">
        {CATEGORIES.map((cat) => (
          <button
            key={cat}
            type="button"
            onClick={() => setCategory(cat)}
            className={`h-8 rounded-full px-3 text-body capitalize transition-colors ${
              category === cat
                ? 'bg-line font-medium text-ink'
                : 'text-mute hover:text-ink'
            }`}
          >
            {cat}
          </button>
        ))}
      </div>

      {loading ? (
        <div className="py-12 text-center text-body text-mute">
          Loading cloud catalog…
        </div>
      ) : filtered.length === 0 ? (
        <div className="rounded-[2px] border border-line bg-wash py-12 text-center text-body text-mute">
          No wallpapers match your filters.
        </div>
      ) : (
        <div className="grid grid-cols-2 gap-x-7 gap-y-9 pt-2 lg:grid-cols-3">
          {filtered.map((wp) => {
            const pct = progress[wp.slug];
            const isInstalled = Boolean(installedSlugs[wp.slug]);
            const resLabel =
              wp.width && wp.width >= 3200
                ? '4K'
                : wp.width && wp.width >= 2400
                  ? '1440p'
                  : '1080p';
            return (
              <div
                key={wp.id}
                onMouseEnter={() => setHoveredId(wp.id)}
                onMouseLeave={() => setHoveredId(null)}
                className="group"
              >
                <div
                  className="relative aspect-video w-full overflow-hidden"
                  style={{
                    background:
                      DEMO_GRADIENTS[wp.slug] ??
                      (wp.tone === 'light'
                        ? 'linear-gradient(135deg, #ECEEE9, #D7DBD2)'
                        : 'linear-gradient(135deg, #18181D, #09090B)'),
                  }}
                >
                  {wp.thumb_url && (
                    <img
                      src={wp.thumb_url}
                      alt={wp.title}
                      className="h-full w-full object-cover transition-transform duration-300 group-hover:scale-[1.02]"
                    />
                  )}
                  {hoveredId === wp.id && wp.preview_url && (
                    <video
                      src={wp.preview_url}
                      muted
                      loop
                      playsInline
                      autoPlay
                      className="absolute inset-0 h-full w-full object-cover"
                    />
                  )}
                </div>

                <div className="mt-3 flex items-start justify-between gap-3">
                  <div className="min-w-0">
                    <div className="truncate text-title font-medium">{wp.title}</div>
                    <div className="mt-0.5 text-body text-mute">
                      {wp.is_official ? 'By Drop' : `By @${wp.creator_name}`}
                    </div>
                    <div className="text-caption text-mute">
                      {[
                        resLabel,
                        wp.media_kind === 'video' ? 'Video' : 'Picture',
                        wp.size_bytes ? formatBytesCompact(wp.size_bytes) : null,
                        wp.license.replace('_', ' '),
                      ]
                        .filter(Boolean)
                        .join(', ')}
                    </div>
                  </div>
                  <ActionButton
                    size="sm"
                    disabled={pct !== undefined || !wp.file_url}
                    onClick={() => void handleDownloadAndApply(wp)}
                  >
                    {pct !== undefined
                      ? `${pct}%`
                      : !wp.file_url
                        ? 'Sample'
                        : isInstalled
                          ? 'Use this'
                          : 'Download'}
                  </ActionButton>
                </div>
              </div>
            );
          })}
        </div>
      )}
    </div>
  );
};
