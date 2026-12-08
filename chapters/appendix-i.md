# Appendix I · Television: A Compact Tutorial

Use these notes as a reference while working the main chapters.

## I.1 Two streams on one timeline

Picture timing and audio timing are distinct requirements. A system can deliver correct pixels and samples yet still look wrong if their clocks drift apart.

### I.1.1 An audio branch

Audio bandwidth and continuity dictate different buffering from video. To diagnose lip-sync error, compare capture-time stamps and playout latency before altering media encoding.

### I.1.2 A video branch

Separate image samples from framing, line timing and refresh. The same resolution can incur very different data rates depending on frame rate, blanking and color representation.

## I.2 Modulation and shared delivery

Modulation maps baseband information to spectrum that a delivery channel can carry. Compare where media multiplexing happens with where radio-frequency channel selection happens; these are different layers.

## I.3 Analog recording limitations

Analog recording stores time-varying representations with bandwidth and noise limits. Generational degradation is different from a deterministic bit copy with a verified checksum.

## I.4 Compression and packets

Digital formats commonly encode video, audio and metadata into shared delivery units. Compression removes representational redundancy; transport framing carries enough structure to separate and synchronize the resulting streams.

## I.5 Broadcast versus wired distribution

One transmitter can serve many receivers, unlike a separately provisioned unicast stream. Compare channel constraints and interference assumptions before applying a broadcast design to cable or vice versa.

## I.6 Satellite link abstraction

A long delivery path adds delay and link-budget constraints. Distinguish physical propagation time from added buffering rather than attributing all latency to distance.

## I.7 Internet video

Play-out buffers absorb variable arrival times at the cost of latency. Adaptive streaming trades quality for continuity under available throughput; verify the bandwidth of each rendition independently from the display size.

## I.8 Entitlement and conditional access

Conditional access is a permission decision separate from reception and decoding. Consider legitimate authorization, billing and renewal boundaries without treating receiver behavior as proof of permission.

### I.8.1 On-demand media

Different viewers can request different offsets in the same title. Resource planning depends on concurrency and individualized delivery, not just the number of catalog entries.

### I.8.2 Switched delivery

A local service area can avoid carrying idle channels by activating shared delivery when requested. This differs from per-viewer on-demand transport; multiple viewers may still consume one program feed.

## I.9 Digital recording

Decide whether retention preserves a received bitstream or a transcoded representation. Time stamps and metadata affect later seeking and synchronization even if decoded video seems identical.

## I.10 Displays and perceived images

Refresh, pixel response and display persistence affect motion differently. Quoting panel resolution does not describe motion blur, viewing-angle response or color behavior.

## I.11 Connectors are not interchangeable layers

Connector shape does not guarantee a common encoding. Check physical signaling, modes, required negotiation and adapter direction separately.
