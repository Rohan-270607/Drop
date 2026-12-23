import React, { useEffect, useMemo, useState } from 'react';
import { convertFileSrc } from '@tauri-apps/api/core';
import { Bookmark, ListPlus, Plus, Trash2 } from 'lucide-react';
import { CreatorAdminTab } from '../components/CreatorAdminTab';
import { CreatorUploadTab } from '../components/CreatorUploadTab';
import { ExploreWallpapersTab } from '../components/ExploreWallpapersTab';
import { PackArtwork } from '../components/PackArtwork';
import { WallpaperGallery } from '../components/WallpaperGallery';
import {
  ActionButton,
  CleanToggle,
  SectionGroup,
  SegmentedPill,
  SettingRow,
} from '../components/SettingRow';
import { getSupabase, type CreatorProfile } from '../lib/cloudCatalog';
import { selectPackVideoUrl } from '../lib/quality';
import { isTauriRuntime } from '../lib/tauriBridge';
import { useDropStore } from '../store/useDropStore';
import type { FilterCategory, SetupPack } from '../types/drop';

type BrowserTab = 'all' | 'library' | 'local' | 'playlist' | 'explore' | 'upload' | 'admin';

const CATEGORY_PILLS: FilterCategory[] = ['All', 'Mono', 'Play', 'Focus', 'Study'];

// Shown on hover, and whenever something inside the tile has keyboard focus.
const TILE_ACTIONS =
  'absolute right-3 bottom-3 flex items-center gap-2 opacity-0 transition-opacity duration-150 group-focus-within:opacity-100 group-hover:opacity-100';
const TILE_ICON =
  'flex h-10 w-10 items-center justify-center rounded-full bg-paper text-ink transition-colors hover:bg-line disabled:opacity-50';
const TILE_USE =
  'h-10 rounded-full bg-ink px-4 text-body font-medium text-paper transition-colors hover:bg-ink/85 disabled:opacity-60';

const PackTile: React.FC<{
  pack: SetupPack;
  isActive: boolean;
  isApplying: boolean;
  isBookmarked: boolean;
  tierLabel: string;
  onApply: () => void;
  onInspect: () => void;
  onBookmark: () => void;
}> = ({
  pack,
  isActive,
  isApplying,
  isBookmarked,
  tierLabel,
  onApply,
  onInspect,
  onBookmark,
}) => {
  const [hovered, setHovered] = useState(false);

  return (
    <div
      onMouseEnter={() => setHovered(true)}
      onMouseLeave={() => setHovered(false)}
      className="group"
    >
      <div
        className={`relative aspect-video overflow-hidden bg-wash ${
          isActive ? 'ring-2 ring-ink ring-offset-4 ring-offset-paper' : ''
        }`}
      >
        <button
          type="button"
          onClick={onInspect}
          aria-label={`About ${pack.title}`}
          className="block h-full w-full"
        >
          <PackArtwork slug={pack.slug} className="h-full w-full" />
          {hovered && pack.pc_preview_url && (
            <video
              src={pack.pc_preview_url}
              muted
              loop
              playsInline
              autoPlay
              className="absolute inset-0 h-full w-full object-cover"
            />
          )}
        </button>

        <div className={TILE_ACTIONS}>
          <button
            type="button"
            onClick={onBookmark}
            aria-pressed={isBookmarked}
            className={TILE_ICON}
            aria-label={isBookmarked ? 'Remove bookmark' : 'Bookmark'}
          >
            <Bookmark className="h-4 w-4" fill={isBookmarked ? 'currentColor' : 'none'} />
          </button>
          <button type="button" disabled={isApplying} onClick={onApply} className={TILE_USE}>
            {isApplying ? 'Setting…' : isActive ? 'Use again' : 'Use this'}
          </button>
        </div>
      </div>

      <div className="mt-3 flex items-baseline justify-between gap-3">
        <span className="truncate text-title font-medium">{pack.title}</span>
        <span className="shrink-0 text-body text-mute tabular-nums">
          {isActive ? 'In use' : tierLabel}
        </span>
      </div>
    </div>
  );
};

export const WallpapersPage: React.FC = () => {
  const packs = useDropStore((s) => s.packs);
  const activePackSlug = useDropStore((s) => s.activePackSlug);
  const activeWallpaperPath = useDropStore((s) => s.activeWallpaperPath);
  const bookmarkedSlugs = useDropStore((s) => s.bookmarkedSlugs);
  const toggleBookmark = useDropStore((s) => s.toggleBookmark);
  const applySetupPack = useDropStore((s) => s.applySetupPack);
  const applyingPackId = useDropStore((s) => s.applyingPackId);
  const setInspectorPack = useDropStore((s) => s.setInspectorPack);

  const importedMedia = useDropStore((s) => s.importedMedia);
  const mediaThumbnails = useDropStore((s) => s.mediaThumbnails);
  const ensureMediaThumbnail = useDropStore((s) => s.ensureMediaThumbnail);
  const applyLocalMediaWallpaper = useDropStore((s) => s.applyLocalMediaWallpaper);
  const importMediaFromDialog = useDropStore((s) => s.importMediaFromDialog);

  const playlist = useDropStore((s) => s.playlist);
  const updatePlaylist = useDropStore((s) => s.updatePlaylist);
  const addToPlaylist = useDropStore((s) => s.addToPlaylist);
  const removeFromPlaylist = useDropStore((s) => s.removeFromPlaylist);
  const nextWallpaper = useDropStore((s) => s.nextWallpaper);

  const videoQuality = useDropStore((s) => s.videoQuality);
  const supportedCodecs = useDropStore((s) => s.supportedCodecs);
  const monitors = useDropStore((s) => s.monitors);
  const monitorMode = useDropStore((s) => s.monitorMode);
  const setMonitorMode = useDropStore((s) => s.setMonitorMode);
  const selectedMonitorId = useDropStore((s) => s.selectedMonitorId);
  const setSelectedMonitorId = useDropStore((s) => s.setSelectedMonitorId);
  const playbackRate = useDropStore((s) => s.playbackRate);
  const setPlaybackRate = useDropStore((s) => s.setPlaybackRate);
  const fpsCap = useDropStore((s) => s.fpsCap);
  const scalingMode = useDropStore((s) => s.scalingMode);
  const mutedDefault = useDropStore((s) => s.mutedDefault);
  const updatePlaybackSettings = useDropStore((s) => s.updatePlaybackSettings);

  const [tab, setTab] = useState<BrowserTab>('all');
  const [catFilter, setCatFilter] = useState<FilterCategory>('All');
  const [hoveredLocalPath, setHoveredLocalPath] = useState<string | null>(null);
  const [creatorProfile, setCreatorProfile] = useState<CreatorProfile | null>(null);

  const loadCreatorProfile = async () => {
    const sb = getSupabase();
    if (!sb) {
      setCreatorProfile(null);
      return;
    }
    const { data: userData } = await sb.auth.getUser();
    const uid = userData.user?.id;
    if (!uid) {
      setCreatorProfile(null);
      return;
    }
    const { data } = await sb.from('profiles').select('*').eq('id', uid).single();
    setCreatorProfile(data ? (data as CreatorProfile) : null);
  };

  useEffect(() => {
    void loadCreatorProfile();
  }, []);

  useEffect(() => {
    for (const item of importedMedia) {
      if (item.media_type === 'video' && mediaThumbnails[item.path] === undefined) {
        void ensureMediaThumbnail(item.path);
      }
    }
  }, [importedMedia, mediaThumbnails, ensureMediaThumbnail]);

  const filteredPacks = useMemo(() => {
    if (catFilter === 'All') return packs;
    if (catFilter === 'Mono' || catFilter === 'Play') {
      return packs.filter((p) => p.skin === catFilter.toLowerCase());
    }
    return packs.filter((p) =>
      p.tags.some((t) => t.toLowerCase() === catFilter.toLowerCase()),
    );
  }, [packs, catFilter]);

  const showLibrary = tab === 'all' || tab === 'library';
  const showLocal = tab === 'all' || tab === 'local';

  return (
    <div className="animate-page-enter">
      <WallpaperGallery />

      <div className="mx-auto max-w-[1328px] pb-16">
        <div className="mb-5 flex flex-wrap items-center justify-between gap-4">
          <h2 className="font-display text-[34px] leading-tight">Library</h2>
          {monitors.length > 1 && (
            <select
              value={selectedMonitorId ?? ''}
              onChange={(e) => setSelectedMonitorId(e.target.value || null)}
              className="h-10 rounded-full border border-edge bg-paper px-4 text-body"
              aria-label="Which display to change"
            >
              <option value="">All displays</option>
              {monitors.map((m, i) => (
                <option key={m.id} value={m.id}>
                  Display {i + 1}, {m.width} × {m.height}
                </option>
              ))}
            </select>
          )}
        </div>

      {/* Browser Bar */}
      <div className="mb-7 flex flex-wrap items-center justify-between gap-3 border-y border-line py-3">
        <SegmentedPill
          value={tab}
          onChange={setTab}
          options={[
            { value: 'all', label: 'All' },
            { value: 'library', label: 'Drop' },
            { value: 'local', label: `Mine (${importedMedia.length})` },
            { value: 'playlist', label: `Playlist (${playlist.items.length})` },
            { value: 'explore', label: 'Explore' },
            { value: 'upload', label: 'Upload' },
            ...(creatorProfile?.role === 'admin'
              ? [{ value: 'admin' as const, label: 'Admin' }]
              : []),
          ]}
        />

        {showLibrary && (
          <div className="flex flex-wrap items-center gap-1">
            {CATEGORY_PILLS.map((cat) => (
              <button
                key={cat}
                type="button"
                onClick={() => setCatFilter(cat)}
                className={`rounded-full h-9 px-3.5 text-body transition ${
                  catFilter === cat
                    ? 'bg-wash font-medium text-ink'
                    : 'text-mute hover:text-ink'
                }`}
              >
                {cat}
              </button>
            ))}
          </div>
        )}
      </div>

      {/* Cloud Explore / Creator Upload / Friends Admin */}
      {tab === 'explore' && (
        <div className="mb-14">
          <ExploreWallpapersTab />
        </div>
      )}
      {tab === 'upload' && (
        <div className="mb-14">
          <CreatorUploadTab
            profile={creatorProfile}
            onProfileChanged={() => void loadCreatorProfile()}
          />
        </div>
      )}
      {tab === 'admin' && creatorProfile?.role === 'admin' && (
        <div className="mb-14">
          <CreatorAdminTab />
        </div>
      )}

      {/* Playlist View */}
      {tab === 'playlist' && (
        <div className="mb-8 rounded-[2px] border border-line bg-wash p-4">
          <div className="mb-3 flex items-center justify-between">
            <div>
              <div className="text-body font-medium text-ink">
                Playlist
              </div>
              <div className="text-body text-mute">
                Keeps going when this window is closed.
              </div>
            </div>
            <div className="flex items-center gap-2">
              <ActionButton size="sm" onClick={() => void nextWallpaper()}>
                Play next
              </ActionButton>
              <ActionButton
                size="sm"
                variant="primary"
                onClick={() => void importMediaFromDialog()}
              >
                <Plus className="h-3.5 w-3.5" />
                <span>Import</span>
              </ActionButton>
            </div>
          </div>

          {playlist.items.length === 0 ? (
            <div className="rounded-[2px] border border-dashed border-line py-8 text-center text-body text-mute">
              Nothing here yet. Add one of your own wallpapers to start a playlist.
            </div>
          ) : (
            <div className="divide-y divide-line">
              {playlist.items.map((itemPath, idx) => {
                const name = itemPath.split(/[\\/]/).pop() ?? itemPath;
                const isCurrent = activeWallpaperPath === itemPath;
                return (
                  <div
                    key={itemPath}
                    className="flex items-center justify-between gap-3 py-2.5"
                  >
                    <button
                      type="button"
                      onClick={() => void applyLocalMediaWallpaper(itemPath, name)}
                      className="flex min-w-0 flex-1 items-center gap-2.5 text-left"
                    >
                      <span className="tabular-nums text-caption text-mute">
                        {String(idx + 1).padStart(2, '0')}
                      </span>
                      <span
                        className={`truncate text-body ${
                          isCurrent ? 'font-medium text-ink' : 'text-mute hover:text-ink'
                        }`}
                      >
                        {name}
                      </span>
                      {isCurrent && (
                        <span className="rounded-full bg-ink/[0.07] px-2 py-0.5 text-caption font-medium text-ink">
                          Active
                        </span>
                      )}
                    </button>
                    <button
                      type="button"
                      onClick={() => void removeFromPlaylist(itemPath)}
                      className="rounded-[2px] p-1 text-mute hover:text-danger"
                      aria-label="Remove from playlist"
                    >
                      <Trash2 className="h-3.5 w-3.5" />
                    </button>
                  </div>
                );
              })}
            </div>
          )}
        </div>
      )}

      {/* Local Imports Grid */}
      {showLocal && (
        <div className="mb-14">
          {tab === 'all' && (
            <div className="mb-3 flex items-center justify-between">
              <h2 className="font-display text-section">
                Your own
              </h2>
              <button
                type="button"
                onClick={() => void importMediaFromDialog()}
                className="text-body font-medium text-mute hover:text-ink"
              >
                Add a file
              </button>
            </div>
          )}

          {importedMedia.length === 0 ? (
            <button
              type="button"
              onClick={() => void importMediaFromDialog()}
              className="block w-full mb-2 cursor-pointer rounded-[2px] border border-dashed border-line bg-wash px-6 py-7 text-center transition hover:border-ink"
            >
              <div className="text-body font-medium text-ink">
                Drag a video or picture into this window
              </div>
              <div className="mt-1 text-body text-mute">
                MP4, WebM, PNG, JPG or WebP. Pictures use no graphics power at all.
              </div>
            </button>
          ) : (
            <div className="grid grid-cols-2 gap-x-7 gap-y-9 lg:grid-cols-3">
              {importedMedia.map((item) => {
                const isActive = activeWallpaperPath === item.path;
                const isImage = item.media_type !== 'video';
                const thumbPath = isImage ? item.path : mediaThumbnails[item.path];
                const thumbUrl =
                  thumbPath && isTauriRuntime() ? convertFileSrc(thumbPath) : null;
                const mediaUrl = isTauriRuntime() ? convertFileSrc(item.path) : null;
                const inQueue = playlist.items.includes(item.path);

                return (
                  <div
                    key={item.path}
                    onMouseEnter={() => setHoveredLocalPath(item.path)}
                    onMouseLeave={() => setHoveredLocalPath(null)}
                    className="group"
                  >
                    <div
                      className={`relative aspect-video overflow-hidden bg-wash ${
                        isActive ? 'ring-2 ring-ink ring-offset-4 ring-offset-paper' : ''
                      }`}
                    >
                      {thumbUrl ? (
                        <img src={thumbUrl} alt="" className="h-full w-full object-cover" />
                      ) : (
                        <div className="flex h-full w-full items-center justify-center text-body text-mute">
                          {isImage ? 'Picture' : 'Video'}
                        </div>
                      )}

                      {hoveredLocalPath === item.path && !isImage && mediaUrl && (
                        <video
                          src={mediaUrl}
                          muted
                          loop
                          playsInline
                          autoPlay
                          className="absolute inset-0 h-full w-full object-cover"
                        />
                      )}

                      <div className={TILE_ACTIONS}>
                        <button
                          type="button"
                          onClick={() => void addToPlaylist(item.path)}
                          disabled={inQueue}
                          className={TILE_ICON}
                          aria-label={inQueue ? 'Already in playlist' : 'Add to playlist'}
                          title={inQueue ? 'Already in playlist' : 'Add to playlist'}
                        >
                          <ListPlus className="h-4 w-4" />
                        </button>
                        <button
                          type="button"
                          onClick={() => void applyLocalMediaWallpaper(item.path, item.filename)}
                          className={TILE_USE}
                        >
                          {isActive ? 'Use again' : 'Use this'}
                        </button>
                      </div>
                    </div>

                    <div className="mt-3 flex items-baseline justify-between gap-3">
                      <span className="truncate text-title font-medium">{item.filename}</span>
                      <span className="shrink-0 text-body text-mute tabular-nums">
                        {isActive ? 'In use' : `${item.size_mb.toFixed(1)} MB`}
                      </span>
                    </div>
                  </div>
                );
              })}
            </div>
          )}
        </div>
      )}

      {/* Curated Setup Packs Grid */}
      {showLibrary && (
        <div className="mb-14">
          {tab === 'all' && (
            <h2 className="mb-3 font-display text-section">
              From Drop
            </h2>
          )}
          <div className="grid grid-cols-2 gap-x-7 gap-y-9 lg:grid-cols-3">
            {filteredPacks.map((pack) => {
              const tier = selectPackVideoUrl(pack, videoQuality, supportedCodecs);
              return (
                <PackTile
                  key={pack.id}
                  pack={pack}
                  isActive={activePackSlug === pack.slug}
                  isApplying={applyingPackId === pack.id}
                  isBookmarked={bookmarkedSlugs.includes(pack.slug)}
                  tierLabel={tier.tierLabel}
                  onApply={() => void applySetupPack(pack)}
                  onInspect={() => setInspectorPack(pack)}
                  onBookmark={() => toggleBookmark(pack.slug)}
                />
              );
            })}
          </div>
        </div>
      )}

      {/* Flat Wallpaper Engine Settings */}
      <SectionGroup title="Playback">
        <SettingRow
          id="row-monitor-mode"
          label="Multiple displays"
          description="Show the same wallpaper everywhere, or stretch one across."
        >
          <SegmentedPill
            size="sm"
            value={monitorMode}
            onChange={(m) => void setMonitorMode(m)}
            options={[
              { value: 'per_monitor', label: 'Separate' },
              { value: 'clone', label: 'Same' },
              { value: 'span', label: 'Stretch' },
            ]}
          />
        </SettingRow>

        <SettingRow
          id="row-playback-speed"
          label="Speed"
          description="Slow a wallpaper down for a calmer desktop."
        >
          <SegmentedPill
            size="sm"
            value={String(playbackRate)}
            onChange={(v) => void setPlaybackRate(Number(v))}
            options={[
              { value: '0.5', label: '0.5×' },
              { value: '0.75', label: '0.75×' },
              { value: '1', label: '1×' },
              { value: '1.25', label: '1.25×' },
              { value: '1.5', label: '1.5×' },
            ]}
          />
        </SettingRow>

        <SettingRow
          id="row-fps-scaling"
          label="Frame rate and fit"
          description="30 uses less power. Fill crops the edges, Fit shows everything."
        >
          <div className="flex flex-wrap items-center gap-2">
            <SegmentedPill
              size="sm"
              value={String(fpsCap)}
              onChange={(v) =>
                void updatePlaybackSettings({ fpsCap: Number(v) as 30 | 60 })
              }
              options={[
                { value: '30', label: '30 fps' },
                { value: '60', label: '60 fps' },
              ]}
            />
            <SegmentedPill
              size="sm"
              value={scalingMode}
              onChange={(s) => void updatePlaybackSettings({ scaling: s })}
              options={[
                { value: 'fill', label: 'Fill' },
                { value: 'fit', label: 'Fit' },
              ]}
            />
          </div>
        </SettingRow>

        <SettingRow label="Sound" description="Play the wallpaper’s own audio.">
          <CleanToggle
            checked={!mutedDefault}
            onChange={(on) => void updatePlaybackSettings({ muted: !on })}
            label="Wallpaper sound"
          />
        </SettingRow>

        <SettingRow
          id="row-playlist-rotation"
          label="Change on a timer"
          description="Moves through your playlist by itself."
        >
          <div className="flex flex-wrap items-center gap-2">
            <SegmentedPill
              size="sm"
              value={playlist.enabled ? String(playlist.interval_minutes) : 'off'}
              onChange={(v) =>
                v === 'off'
                  ? void updatePlaylist({ enabled: false })
                  : void updatePlaylist({ enabled: true, interval_minutes: Number(v) })
              }
              options={[
                { value: 'off', label: 'Off' },
                { value: '15', label: '15 min' },
                { value: '30', label: '30 min' },
                { value: '60', label: '1 hour' },
              ]}
            />
            <ActionButton
              size="sm"
              variant={playlist.shuffle ? 'primary' : 'secondary'}
              onClick={() => void updatePlaylist({ shuffle: !playlist.shuffle })}
            >
              {playlist.shuffle ? 'Shuffled' : 'Shuffle'}
            </ActionButton>
          </div>
        </SettingRow>
      </SectionGroup>
      </div>
    </div>
  );
};
