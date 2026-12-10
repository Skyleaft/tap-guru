<script lang="ts">
	import { Button, Card, Icon } from 'm3-svelte';
	import iconChevronLeft from '@ktibow/iconset-material-symbols/chevron-left';
	import iconChevronRight from '@ktibow/iconset-material-symbols/chevron-right';
	import iconToday from '@ktibow/iconset-material-symbols/today';
	import type { HolidayItem, RecapDailyItem } from '$lib/api/client';

	let {
		workingDays = [1, 2, 3, 4, 5],
		holidays = [],
		dailyRecap = [],
		selectedUserId = '',
		initialMonth = '',
		onSelectDate
	}: {
		workingDays?: number[];
		holidays?: HolidayItem[];
		dailyRecap?: RecapDailyItem[];
		selectedUserId?: string;
		initialMonth?: string;
		onSelectDate?: (dateStr: string) => void;
	} = $props();

	const monthNames = [
		'Januari',
		'Februari',
		'Maret',
		'April',
		'Mei',
		'Juni',
		'Juli',
		'Agustus',
		'September',
		'Oktober',
		'November',
		'Desember'
	];
	const weekdayHeaders = ['Sen', 'Sel', 'Rab', 'Kam', 'Jum', 'Sab', 'Min'];

	function parseInitialMonth(): { year: number; month: number } {
		if (/^\d{4}-\d{2}/.test(initialMonth)) {
			const [y, m] = initialMonth.split('-').map(Number);
			if (y && m >= 1 && m <= 12) return { year: y, month: m - 1 };
		}
		const now = new Date();
		return { year: now.getFullYear(), month: now.getMonth() };
	}

	const init = parseInitialMonth();
	let viewYear = $state(init.year);
	let viewMonth = $state(init.month);

	const todayIso = $derived.by(() => {
		const now = new Date();
		const y = now.getFullYear();
		const m = String(now.getMonth() + 1).padStart(2, '0');
		const d = String(now.getDate()).padStart(2, '0');
		return `${y}-${m}-${d}`;
	});

	const holidayMap = $derived.by(() => {
		const map = new Map<string, HolidayItem>();
		for (const h of holidays) {
			map.set(h.holiday_date, h);
		}
		return map;
	});

	const recapByDate = $derived.by(() => {
		const map = new Map<string, RecapDailyItem[]>();
		for (const item of dailyRecap) {
			const list = map.get(item.work_date) ?? [];
			list.push(item);
			map.set(item.work_date, list);
		}
		return map;
	});

	type CalendarCell = {
		dateStr: string;
		dayNum: number;
		inMonth: boolean;
		isoDow: number;
		isWorkingDay: boolean;
		isToday: boolean;
		holiday: HolidayItem | null;
		items: RecapDailyItem[];
	};

	const cells = $derived.by((): CalendarCell[] => {
		const firstOfMonth = new Date(viewYear, viewMonth, 1);
		const jsDow = firstOfMonth.getDay(); // 0=Sun..6=Sat
		const isoStart = jsDow === 0 ? 7 : jsDow; // 1=Mon..7=Sun
		const leading = isoStart - 1;
		const daysInMonth = new Date(viewYear, viewMonth + 1, 0).getDate();
		const totalCells = Math.ceil((leading + daysInMonth) / 7) * 7;

		const out: CalendarCell[] = [];
		for (let i = 0; i < totalCells; i++) {
			const date = new Date(viewYear, viewMonth, 1 - leading + i);
			const y = date.getFullYear();
			const m = String(date.getMonth() + 1).padStart(2, '0');
			const d = String(date.getDate()).padStart(2, '0');
			const dateStr = `${y}-${m}-${d}`;
			const rawDow = date.getDay();
			const isoDow = rawDow === 0 ? 7 : rawDow;
			const holiday = holidayMap.get(dateStr) ?? null;

			out.push({
				dateStr,
				dayNum: date.getDate(),
				inMonth: date.getMonth() === viewMonth,
				isoDow,
				isWorkingDay: workingDays.includes(isoDow),
				isToday: dateStr === todayIso,
				holiday,
				items: recapByDate.get(dateStr) ?? []
			});
		}
		return out;
	});

	function prevMonth() {
		if (viewMonth === 0) {
			viewYear -= 1;
			viewMonth = 11;
		} else {
			viewMonth -= 1;
		}
	}

	function nextMonth() {
		if (viewMonth === 11) {
			viewYear += 1;
			viewMonth = 0;
		} else {
			viewMonth += 1;
		}
	}

	function goToday() {
		const now = new Date();
		viewYear = now.getFullYear();
		viewMonth = now.getMonth();
	}

	function summarizeDay(items: RecapDailyItem[]) {
		let hadir = 0;
		let telat = 0;
		let leave = 0;
		let alpha = 0;
		for (const item of items) {
			if (item.effective_status === 'HADIR') hadir += 1;
			else if (item.effective_status === 'TERLAMBAT') telat += 1;
			else if (
				item.effective_status === 'IZIN' ||
				item.effective_status === 'SAKIT' ||
				item.effective_status === 'CUTI'
			) {
				leave += 1;
			} else if (item.effective_status === 'ALPHA') {
				alpha += 1;
			}
		}
		return { hadir, telat, leave, alpha };
	}
</script>

<Card variant="elevated">
	<div class="calendar-wrap">
		<div class="cal-header">
			<div class="cal-title-group">
				<h2>{monthNames[viewMonth]} {viewYear}</h2>
				<div class="cal-legend">
					<span class="legend-item">
						<span class="dot dot-work"></span> Hari Kerja
					</span>
					<span class="legend-item">
						<span class="dot dot-off"></span> Libur Rutin
					</span>
					<span class="legend-item">
						<span class="dot dot-holiday"></span> Hari Libur
					</span>
				</div>
			</div>

			<div class="cal-nav">
				<Button variant="outlined" size="s" iconType="left" onclick={goToday}>
					<Icon icon={iconToday} />
					Hari Ini
				</Button>
				<Button variant="tonal" size="s" iconType="full" title="Bulan sebelumnya" onclick={prevMonth}>
					<Icon icon={iconChevronLeft} />
				</Button>
				<Button variant="tonal" size="s" iconType="full" title="Bulan berikutnya" onclick={nextMonth}>
					<Icon icon={iconChevronRight} />
				</Button>
			</div>
		</div>

		<div class="cal-grid-scroll">
			<div class="cal-grid">
				{#each weekdayHeaders as header, idx (header)}
					<div class="cal-weekday" class:non-working={!workingDays.includes(idx + 1)}>
						{header}
					</div>
				{/each}

				{#each cells as cell (cell.dateStr)}
					{@const summary = !selectedUserId && cell.items.length > 0 ? summarizeDay(cell.items) : null}
					<button
						type="button"
						class="cal-cell"
						class:muted-month={!cell.inMonth}
						class:non-working={!cell.isWorkingDay}
						class:is-holiday={cell.holiday !== null}
						class:is-today={cell.isToday}
						class:clickable={Boolean(onSelectDate)}
						onclick={() => onSelectDate?.(cell.dateStr)}
					>
						<div class="cell-top">
							<span class="day-num">{cell.dayNum}</span>
							{#if cell.isToday}
								<span class="today-tag">Hari Ini</span>
							{:else if cell.holiday}
								<span class="holiday-tag">Libur</span>
							{:else if !cell.isWorkingDay}
								<span class="off-tag">Off</span>
							{/if}
						</div>

						{#if cell.holiday}
							<div class="holiday-desc" title={cell.holiday.description}>
								{cell.holiday.description}
							</div>
						{/if}

						{#if selectedUserId && cell.items.length > 0}
							{@const single = cell.items[0]}
							<span class={`status-pill mini-pill status-${single.effective_status.toLowerCase()}`}>
								{single.effective_status}
							</span>
						{:else if summary && (summary.hadir + summary.telat + summary.leave + summary.alpha > 0)}
							<div class="summary-pills">
								{#if summary.hadir > 0}
									<span class="mini-stat stat-hadir">{summary.hadir} H</span>
								{/if}
								{#if summary.telat > 0}
									<span class="mini-stat stat-telat">{summary.telat} T</span>
								{/if}
								{#if summary.leave > 0}
									<span class="mini-stat stat-leave">{summary.leave} I</span>
								{/if}
								{#if summary.alpha > 0}
									<span class="mini-stat stat-alpha">{summary.alpha} A</span>
								{/if}
							</div>
						{/if}
					</button>
				{/each}
			</div>
		</div>
	</div>
</Card>

<style>
	.calendar-wrap {
		display: flex;
		flex-direction: column;
		gap: 16px;
		padding: 8px;
	}

	.cal-header {
		display: flex;
		justify-content: space-between;
		align-items: center;
		gap: 12px;
		flex-wrap: wrap;
	}

	.cal-title-group {
		display: flex;
		flex-direction: column;
		gap: 6px;
	}

	h2 {
		margin: 0;
		font-size: 1.25rem;
		font-weight: 700;
	}

	.cal-legend {
		display: flex;
		gap: 14px;
		flex-wrap: wrap;
		font-size: 0.78rem;
		color: var(--m3c-on-surface-variant);
	}

	.legend-item {
		display: inline-flex;
		align-items: center;
		gap: 6px;
	}

	.dot {
		width: 10px;
		height: 10px;
		border-radius: 999px;
		display: inline-block;
	}

	.dot-work {
		background: var(--m3c-primary);
	}

	.dot-off {
		background: var(--m3c-outline);
	}

	.dot-holiday {
		background: var(--m3c-error);
	}

	.cal-nav {
		display: flex;
		align-items: center;
		gap: 8px;
	}

	.cal-grid-scroll {
		overflow-x: auto;
	}

	.cal-grid {
		display: grid;
		grid-template-columns: repeat(7, minmax(92px, 1fr));
		gap: 8px;
		min-width: 660px;
	}

	.cal-weekday {
		text-align: center;
		font-size: 0.78rem;
		font-weight: 700;
		padding: 6px 4px;
		color: var(--m3c-on-surface-variant);
		text-transform: uppercase;
		letter-spacing: 0.04em;
	}

	.cal-weekday.non-working {
		color: var(--m3c-error);
		opacity: 0.85;
	}

	.cal-cell {
		appearance: none;
		text-align: left;
		font: inherit;
		min-height: 94px;
		padding: 8px;
		border-radius: 14px;
		border: 1px solid color-mix(in srgb, var(--m3c-outline-variant) 55%, transparent);
		background: var(--m3c-surface-container-low);
		color: var(--m3c-on-surface);
		display: flex;
		flex-direction: column;
		gap: 6px;
		transition: border-color 120ms ease, background-color 120ms ease;
	}

	.cal-cell.clickable {
		cursor: pointer;
	}

	.cal-cell.clickable:hover {
		border-color: var(--m3c-primary);
		background: var(--m3c-surface-container);
	}

	.cal-cell.muted-month {
		opacity: 0.45;
	}

	.cal-cell.non-working {
		background: color-mix(in srgb, var(--m3c-surface-container-highest) 55%, transparent);
	}

	.cal-cell.is-holiday {
		background: color-mix(in srgb, var(--m3c-error-container) 45%, var(--m3c-surface));
		border-color: color-mix(in srgb, var(--m3c-error) 40%, transparent);
	}

	.cal-cell.is-today {
		border: 2px solid var(--m3c-primary);
	}

	.cell-top {
		display: flex;
		justify-content: space-between;
		align-items: center;
		gap: 4px;
	}

	.day-num {
		font-weight: 700;
		font-size: 0.92rem;
	}

	.today-tag,
	.holiday-tag,
	.off-tag {
		font-size: 0.68rem;
		font-weight: 700;
		padding: 2px 6px;
		border-radius: 999px;
	}

	.today-tag {
		background: var(--m3c-primary);
		color: var(--m3c-on-primary);
	}

	.holiday-tag {
		background: var(--m3c-error-container);
		color: var(--m3c-on-error-container);
	}

	.off-tag {
		background: var(--m3c-surface-container-high);
		color: var(--m3c-on-surface-variant);
	}

	.holiday-desc {
		font-size: 0.74rem;
		line-height: 1.25;
		color: var(--m3c-on-error-container);
		display: -webkit-box;
		-webkit-line-clamp: 2;
		line-clamp: 2;
		-webkit-box-orient: vertical;
		overflow: hidden;
	}

	.mini-pill {
		font-size: 0.68rem;
		padding: 2px 8px;
		align-self: flex-start;
	}

	.summary-pills {
		display: flex;
		flex-wrap: wrap;
		gap: 4px;
		margin-top: auto;
	}

	.mini-stat {
		font-size: 0.68rem;
		font-weight: 700;
		padding: 2px 6px;
		border-radius: 6px;
	}

	.stat-hadir {
		background: color-mix(in srgb, #16a34a 18%, transparent);
		color: light-dark(#15803d, #86efac);
	}

	.stat-telat {
		background: color-mix(in srgb, #f59e0b 20%, transparent);
		color: light-dark(#b45309, #fde68a);
	}

	.stat-leave {
		background: color-mix(in srgb, var(--m3c-tertiary-container) 75%, transparent);
		color: var(--m3c-on-tertiary-container);
	}

	.stat-alpha {
		background: var(--m3c-error-container);
		color: var(--m3c-on-error-container);
	}
</style>
