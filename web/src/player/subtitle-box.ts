// SPDX-License-Identifier: AGPL-3.0-or-later

/** Positions a subtitle overlay inside the video's object-contain box. */
export function subtitleBox(video: HTMLVideoElement, overlay: HTMLElement) {
  const { clientWidth, clientHeight, offsetLeft, offsetTop, videoWidth, videoHeight } = video
  if (!videoWidth || !videoHeight || !clientWidth || !clientHeight) return null
  const scale = Math.min(clientWidth / videoWidth, clientHeight / videoHeight)
  const [width, height] = [videoWidth * scale, videoHeight * scale]
  Object.assign(overlay.style, {
    width: `${Math.round(width)}px`,
    height: `${Math.round(height)}px`,
    left: `${offsetLeft + (clientWidth - width) / 2}px`,
    top: `${offsetTop + (clientHeight - height) / 2}px`,
  })
  const ratio = devicePixelRatio || 1
  return { width: Math.round(width * ratio), height: Math.round(height * ratio), storageWidth: videoWidth, storageHeight: videoHeight }
}
