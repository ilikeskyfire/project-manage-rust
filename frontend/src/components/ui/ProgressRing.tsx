import { useEffect, useState } from 'react'

export function ProgressRing({
  percent,
  size = 72,
  stroke = 7,
}: {
  percent: number
  size?: number
  stroke?: number
}) {
  const r = (size - stroke) / 2
  const c = 2 * Math.PI * r
  const targetOffset = c * (1 - Math.min(100, Math.max(0, percent)) / 100)
  const [offset, setOffset] = useState(c)

  useEffect(() => {
    const t = setTimeout(() => setOffset(targetOffset), 60)
    return () => clearTimeout(t)
  }, [targetOffset])

  return (
    <svg
      width={size}
      height={size}
      viewBox={`0 0 ${size} ${size}`}
      role="img"
      aria-label={`进度 ${percent}%`}
      className="animate-progress-pop"
      style={{ transformOrigin: 'center' }}
    >
      <circle cx={size / 2} cy={size / 2} r={r} fill="none" stroke="var(--color-bg)" strokeWidth={stroke} />
      <circle
        cx={size / 2}
        cy={size / 2}
        r={r}
        fill="none"
        stroke="var(--color-primary)"
        strokeWidth={stroke}
        strokeDasharray={c}
        strokeDashoffset={offset}
        strokeLinecap="round"
        transform={`rotate(-90 ${size / 2} ${size / 2})`}
        style={{ transition: 'stroke-dashoffset 0.9s cubic-bezier(0.4, 0, 0.2, 1)' }}
      />
      <text x="50%" y="50%" dominantBaseline="central" textAnchor="middle" className="fill-ink text-sm font-semibold">
        {percent}%
      </text>
    </svg>
  )
}
