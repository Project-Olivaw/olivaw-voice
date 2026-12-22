# 05. Timing: why the voice cannot slow a control loop down

Every Olivaw robot runs its control loop as an Embassy task on one cooperative executor: ESTEL at
250 Hz (4 ms), the rover and Zancudo at their tick, Lazaro at 50 Hz. A voice task on the same
executor delays the control task only while the voice task is running between two `.await`s. The
kit keeps that time short, bounded and measured, and keeps everything else out of the way.

## The rules the code follows

1. **Hardware keeps the audio clock.** The buzzer's square wave comes from the LEDC; the amplifier's
   bits come from the I2S peripheral and its DMA; the clip player decodes on its own chip. The CPU
   never touches anything at the audio rate, so no interrupt fires 16 000 times a second.
2. **Bounded work per wake-up.**
   - Buzzer: one step every 4 ms: compute one pitch (a few float operations), reprogram one LEDC
     timer and one duty register. Microseconds.
   - Amplifier: one chunk of 128 samples (8 ms of sound) per wake-up, never more: the loop renders
     exactly what one DMA descriptor holds. Estimated 100 to 300 us on the ESP32 at 240 MHz
     `[measure]`.
   - Clip player: every 20 ms, at most one 10-byte frame into the UART FIFO.
3. **The robot never waits for the voice.** `VoiceLink::say` copies the request into an Embassy
   `Signal` inside a short critical section (about a kilobyte) and returns. A newer request replaces
   an older one not yet picked up. There is no queue to fill and no lock the control loop shares.
4. **The voice never waits for the hardware.** No acknowledgements, no reads that can hang: the
   DFPlayer's BUSY pin is sampled, its replies are optional. With nothing wired, every task runs
   into thin air.
5. **Late audio is a glitch, not a delay.** If the amplifier task is ever late (the control task
   held the executor longer than the 32 ms ring), the DMA runs dry and stops; the task restarts the
   stream on its next wake-up. The robot loses nothing.
6. **Idle costs nothing.** The buzzer task sleeps on the request signal when it has nothing to say.
   The amplifier keeps streaming silence (one chunk every 8 ms) so the amplifier's input never
   jumps; a robot that wants zero cost can stop the task when the voice is disabled.

## Measured, not assumed

`VoiceLink::worst_us()` is the longest single wake-up the task has had; the bench prints it every
10 s. That number is the most the voice can add to the control loop's jitter. Write it into the
robot's docs at bring-up and compare it with the control period:

| Robot | Control period | Voice budget at 5 percent | Buzzer (expected) | Amplifier (estimated) |
| --- | --- | --- | --- | --- |
| ESTEL | 4 ms | 200 us | well under | 100 to 300 us `[measure]`: borderline |
| Zancudo, rover | their `TICK_MS` | 5 percent of it | well under | fine at 20 ms ticks |
| Lazaro | 20 ms | 1 ms | well under | S2 without FPU: `[measure]` |

## When the budget is tight (ESTEL with the amplifier)

Three options, cheapest first:

1. **Smaller chunks.** Halve `voice_esp::pcm::CHUNK` (64 samples, 4 ms) and the ring with it:
   half the work per wake-up, twice the wake-ups.
2. **Run the control loop at a higher priority.** esp-rtos can run a second executor from an
   interrupt (`InterruptExecutor`): a control task there preempts the voice task at any point.
3. **The second core.** The classic ESP32 has two cores; esp-rtos can start an executor on the
   second one and run only the voice there. The control core never sees the voice at all.

The buzzer needs none of this.
