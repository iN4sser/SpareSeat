// Collects the sound in blocks. Left is the meeting, right is the microphone.
registerProcessor('tap', class extends AudioWorkletProcessor {
  constructor(o) {
    super();
    this.channels = o.processorOptions.channels;
    this.block = new Int16Array(3200 * this.channels);
    this.at = 0;
  }
  process(inputs) {
    const length = 128;
    for (let i = 0; i < length; i++) {
      for (let c = 0; c < this.channels; c++) {
        const input = inputs[c] || [];
        let v = 0;
        for (const side of input) v += side[i] / input.length;
        this.block[this.at++] = Math.max(-1, Math.min(1, v)) * 32767;
      }
      if (this.at === this.block.length) {
        this.port.postMessage(this.block.slice().buffer);
        this.at = 0;
      }
    }
    return true;
  }
});
