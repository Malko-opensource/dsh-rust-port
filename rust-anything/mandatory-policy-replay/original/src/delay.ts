
export function nextDelay(interval: number, backoff: number, jitter: number, failures: number, sample: number): number {
  return ({config: {intervalMs: interval, maxBackoffMs: backoff, jitter}, failures, random: () => sample,
    compute() {
      const base = Math.min(this.config.maxBackoffMs, this.config.intervalMs * 2 ** Math.min(this.failures, 20))
      const delay = Math.min(this.config.maxBackoffMs, Math.round(base * (1 + this.random() * this.config.jitter)))
      return delay
    }
  }).compute()
}
