import { useEffect, useState } from 'react'
import { useParams } from 'react-router-dom'
import dayjs from 'dayjs'
import { useCreateTimeEntry, useDeleteTimeEntry, useTimeEntries } from '../../hooks/useTime'
import { ConfirmDialog } from '../../components/ui/ConfirmDialog'

function format(sec: number): string {
  const h = Math.floor(sec / 3600)
  const m = Math.floor((sec % 3600) / 60)
  const s = sec % 60
  return [h, m, s].map((x) => String(x).padStart(2, '0')).join(':')
}

export default function Time() {
  const { projectId } = useParams()
  const entries = useTimeEntries(projectId!).data?.items ?? []
  const createEntry = useCreateTimeEntry(projectId!)
  const deleteEntry = useDeleteTimeEntry(projectId!)

  const [confirmDelete, setConfirmDelete] = useState<string | null>(null)
  const [running, setRunning] = useState(false)
  const [seconds, setSeconds] = useState(0)
  const [date, setDate] = useState(dayjs().format('YYYY-MM-DD'))
  const [hours, setHours] = useState('')
  const [note, setNote] = useState('')

  useEffect(() => {
    if (!running) return
    const id = setInterval(() => setSeconds((s) => s + 1), 1000)
    return () => clearInterval(id)
  }, [running])

  async function stopTimer(): Promise<void> {
    setRunning(false)
    const h = Math.round((seconds / 3600) * 100) / 100
    if (h >= 0.1) {
      await createEntry.mutateAsync({ date: dayjs().format('YYYY-MM-DD'), hours: h, note: '计时记录' })
    }
    setSeconds(0)
  }

  async function handleAdd(): Promise<void> {
    const h = Number(hours)
    if (!date || !h || h <= 0 || h > 24) return
    await createEntry.mutateAsync({ date, hours: h, note })
    setHours('')
    setNote('')
  }

  const weekTotal = entries.reduce((s, e) => s + e.hours, 0)

  return (
    <div>
      <h1 className="text-[26px] font-semibold text-ink">工时</h1>

      <div className="mt-6 grid grid-cols-1 gap-8 border-b border-line pb-6 lg:grid-cols-2">
        <section>
          <h2 className="text-sm font-semibold text-ink">计时器</h2>
          <div className="mt-3 text-4xl font-semibold text-ink">{format(seconds)}</div>
          <div className="mt-3 flex gap-2">
            {!running ? (
              <button type="button" onClick={() => setRunning(true)} className="rounded-control bg-primary px-4 py-2 text-sm text-white hover:bg-primary-hover">
                开始
              </button>
            ) : (
              <button type="button" onClick={stopTimer} className="rounded-control bg-primary px-4 py-2 text-sm text-white hover:bg-primary-hover">
                结束
              </button>
            )}
          </div>
        </section>

        <section>
          <h2 className="text-sm font-semibold text-ink">补记一条</h2>
          <div className="mt-3 flex flex-wrap gap-2">
            <input type="date" value={date} onChange={(e) => setDate(e.target.value)} className="rounded-control border border-line px-3 py-2 text-sm" />
            <input type="number" step="0.5" min="0.1" max="24" value={hours} onChange={(e) => setHours(e.target.value)} placeholder="小时" className="rounded-control border border-line px-3 py-2 text-sm" />
            <input value={note} onChange={(e) => setNote(e.target.value)} placeholder="做了什么（可选）" className="rounded-control border border-line px-3 py-2 text-sm" />
            <button type="button" onClick={handleAdd} className="rounded-control bg-primary px-4 py-2 text-sm text-white hover:bg-primary-hover">
              保存
            </button>
          </div>
        </section>
      </div>

      <section className="mt-6">
        <div className="flex items-center justify-between">
          <h2 className="text-sm font-semibold text-ink">记录</h2>
          <span className="text-sm text-ink-2">合计 {weekTotal.toFixed(1)} 小时</span>
        </div>
        <div className="mt-1">
          {entries.length === 0 ? (
            <div className="py-2 text-sm text-ink-3">暂无工时记录</div>
          ) : (
            entries.map((e) => (
              <div key={e.id} className="flex items-center justify-between border-b border-line py-2.5 text-sm">
                <span className="text-ink-2">{dayjs(e.date).format('M月D日')}</span>
                <span className="flex-1 truncate px-3 text-ink">{e.note || '—'}</span>
                <span className="text-ink">{e.hours}h</span>
                <button type="button" onClick={() => setConfirmDelete(e.id)} className="ml-3 text-xs text-ink-3 hover:text-critical">
                  删除
                </button>
              </div>
            ))
          )}
        </div>
      </section>

      <ConfirmDialog
        open={!!confirmDelete}
        title="删除工时记录"
        description="确定删除这条工时记录？"
        confirmLabel="删除"
        onConfirm={() => {
          if (confirmDelete) deleteEntry.mutate(confirmDelete)
          setConfirmDelete(null)
        }}
        onCancel={() => setConfirmDelete(null)}
      />
    </div>
  )
}
