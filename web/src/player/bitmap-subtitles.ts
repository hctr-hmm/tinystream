// SPDX-License-Identifier: AGPL-3.0-or-later

import { subtitleBox } from './subtitle-box'

type Picture = { x: number; y: number; width: number; height: number; offset: number; length: number }
type Cue = { from: number; to: number | null; width: number; height: number; pictures: Picture[] }
type Index = { images: string; cues: Cue[] }
type Load = { abort: AbortController; bitmaps?: ImageBitmap[]; retryAt?: number }

export class BitmapSubtitleRenderer {
  private canvas = document.createElement('canvas')
  private context = this.canvas.getContext('2d')
  private request = new AbortController()
  private observer = new ResizeObserver(() => this.resize())
  private callback = 0
  private index: Index | null = null
  private active: Cue | undefined
  private painted: Cue | undefined
  private loads = new Map<Cue, Load>()

  constructor(private video: HTMLVideoElement, private base: string, readonly track: string) {}

  async start() {
    const { signal } = this.request
    if (signal.aborted) return
    const response = await fetch(`${this.base}/bitmap-subtitles/${this.track}/index.json`, { signal })
    if (!response.ok) throw new Error(`image subtitle request failed: ${response.status}`)
    this.index = await response.json() as Index
    if (signal.aborted) return

    this.canvas.className = 'subtitles'
    this.canvas.style.cssText = 'position: absolute; pointer-events: none'
    this.video.insertAdjacentElement('afterend', this.canvas)
    this.observer.observe(this.video)
    this.video.addEventListener('resize', this.resize)
    this.video.addEventListener('loadeddata', this.rearm)
    this.video.addEventListener('seeked', this.atCurrentTime)
    this.video.addEventListener('emptied', this.clear)
    this.video.addEventListener('seeking', this.clear)
    this.resize()
    this.rearm()
  }

  private resize = () => {
    const box = subtitleBox(this.video, this.canvas)
    if (!box || (box.width === this.canvas.width && box.height === this.canvas.height)) return
    this.canvas.width = box.width
    this.canvas.height = box.height
    this.painted = undefined
    this.paint()
  }

  private rearm = () => {
    this.video.cancelVideoFrameCallback(this.callback)
    this.callback = this.video.requestVideoFrameCallback(this.frame)
    this.atCurrentTime()
  }

  private atCurrentTime = () => this.update(this.video.currentTime)

  private frame = (_: number, frame: VideoFrameCallbackMetadata) => {
    this.callback = this.video.requestVideoFrameCallback(this.frame)
    this.update(frame.mediaTime)
  }

  private clear = () => {
    this.active = undefined
    this.paint()
  }

  private update(time: number) {
    if (!this.index || this.video.readyState < HTMLMediaElement.HAVE_CURRENT_DATA || this.video.seeking) return
    const { cues } = this.index
    let lo = 0
    let hi = cues.length
    while (lo < hi) {
      const mid = Math.floor((lo + hi) / 2)
      if (cues[mid].from <= time) lo = mid + 1
      else hi = mid
    }
    const last = cues[lo - 1]
    this.active = last && (last.to === null || last.to > time) ? last : undefined
    const next = cues[lo]
    const ahead = next && next.from <= time + 10 ? next : undefined
    for (const cue of this.loads.keys()) {
      if (cue !== this.active && cue !== ahead) this.evict(cue)
    }
    if (this.active) this.prepare(this.active)
    if (ahead) this.prepare(ahead)
    this.paint()
  }

  private prepare(cue: Cue) {
    const load = this.loads.get(cue)
    if (load && (load.retryAt ?? Infinity) > performance.now()) return
    const entry: Load = { abort: new AbortController() }
    this.loads.set(cue, entry)
    void this.load(cue, entry.abort.signal).then((bitmaps) => {
      if (entry.abort.signal.aborted) {
        bitmaps.forEach((bitmap) => bitmap.close())
        return
      }
      entry.bitmaps = bitmaps
      this.paint()
    }).catch((error) => {
      if (entry.abort.signal.aborted) return
      entry.retryAt = performance.now() + 2000
      console.warn('image subtitles', error)
    })
  }

  private async load(cue: Cue, signal: AbortSignal) {
    const start = cue.pictures[0].offset
    const last = cue.pictures[cue.pictures.length - 1]
    const end = last.offset + last.length - 1
    const response = await fetch(`${this.base}/bitmap-subtitles/${this.track}/${this.index!.images}`, {
      headers: { Range: `bytes=${start}-${end}` }, signal,
    })
    if (response.status !== 206) throw new Error(`image subtitle range request failed: ${response.status}`)
    const blob = await response.blob()
    const bitmaps: ImageBitmap[] = []
    try {
      for (const { offset, length } of cue.pictures) {
        signal.throwIfAborted()
        bitmaps.push(await createImageBitmap(blob.slice(offset - start, offset - start + length, 'image/png')))
      }
      return bitmaps
    } catch (error) {
      bitmaps.forEach((bitmap) => bitmap.close())
      throw error
    }
  }

  private paint() {
    if (!this.context) return
    const cue = this.active
    const bitmaps = cue && this.loads.get(cue)?.bitmaps
    const drawn = bitmaps ? cue : undefined
    if (drawn === this.painted) return
    this.painted = drawn
    this.context.clearRect(0, 0, this.canvas.width, this.canvas.height)
    if (!cue || !bitmaps) return
    const sx = this.canvas.width / cue.width
    const sy = this.canvas.height / cue.height
    for (const [i, { x, y, width, height }] of cue.pictures.entries()) {
      this.context.drawImage(bitmaps[i], x * sx, y * sy, width * sx, height * sy)
    }
  }

  private evict(cue: Cue) {
    const load = this.loads.get(cue)!
    load.abort.abort()
    load.bitmaps?.forEach((bitmap) => bitmap.close())
    this.loads.delete(cue)
  }

  destroy() {
    this.request.abort()
    for (const cue of this.loads.keys()) this.evict(cue)
    this.observer.disconnect()
    this.video.cancelVideoFrameCallback(this.callback)
    this.video.removeEventListener('resize', this.resize)
    this.video.removeEventListener('loadeddata', this.rearm)
    this.video.removeEventListener('seeked', this.atCurrentTime)
    this.video.removeEventListener('emptied', this.clear)
    this.video.removeEventListener('seeking', this.clear)
    this.canvas.remove()
  }
}
