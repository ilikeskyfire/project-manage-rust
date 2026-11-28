import type { CSSProperties } from 'react'

const COVER_STYLES: Record<string, string> = {
  'gradient-1': 'linear-gradient(135deg, #e4552b, #f2994a)',
  'gradient-2': 'linear-gradient(135deg, #5b8def, #7c6ff0)',
  'gradient-3': 'linear-gradient(135deg, #4fae7c, #38b2ac)',
  'gradient-4': 'linear-gradient(135deg, #c93c3c, #e8a33d)',
}

function isImage(cover: string): boolean {
  return cover.startsWith('/uploads/') || cover.startsWith('data:') || cover.startsWith('http')
}

export function coverBackground(cover: string): CSSProperties {
  if (isImage(cover)) {
    return { backgroundImage: `url(${cover})`, backgroundSize: 'cover', backgroundPosition: 'center' }
  }
  return { background: COVER_STYLES[cover] ?? COVER_STYLES['gradient-1'] }
}

export function coverCss(cover: string): string {
  return COVER_STYLES[cover] ?? COVER_STYLES['gradient-1']
}
