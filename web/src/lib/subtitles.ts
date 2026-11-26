// SPDX-License-Identifier: AGPL-3.0-or-later

import type { SubtitleTrack } from './api'

const BITMAP_SUBTITLES = ['hdmv_pgs_subtitle', 'dvd_subtitle', 'dvb_subtitle', 'xsub']

export const isBitmapSubtitle = (track: SubtitleTrack) => BITMAP_SUBTITLES.includes(track.codec)
export const playableSubtitle = (track: SubtitleTrack) => track.supported || isBitmapSubtitle(track)
