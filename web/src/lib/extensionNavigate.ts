// SPDX-License-Identifier: AGPL-3.0-or-later

export type ExtensionNavigateTarget =
  | { kind: 'internal'; to: string }
  | { kind: 'external'; url: string }

const CONTROL_CHARS = /\p{Cc}/u

export function classifyNavigateTarget(raw: string): ExtensionNavigateTarget | null {
  if (!raw || CONTROL_CHARS.test(raw) || raw !== raw.trim()) return null
  if (raw.startsWith('/')) {
    if (raw.startsWith('//') || raw.startsWith('/\\')) return null
    return { kind: 'internal', to: raw }
  }
  try {
    const url = new URL(raw)
    if (url.protocol !== 'http:' && url.protocol !== 'https:') return null
    return { kind: 'external', url: url.href }
  } catch {
    return null
  }
}
