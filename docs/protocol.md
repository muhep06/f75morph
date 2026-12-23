# AULA F75 settings protocol

Our own description of what the keyboard does, worked out by observing it. Nothing here
comes from AULA. Everything marked _verified_ was tried on a real keyboard. f75morph sends
only the commands listed in this document.

## Links

| Link         | USB IDs       | Channel                                   |
| ------------ | ------------- | ----------------------------------------- |
| 2.4G dongle  | `3554:FA09`   | vendor collection, usage page `0xFF02`    |
| Bluetooth LE | `3554:FA07`   | vendor collection, usage page `0xFF02`    |
| Cable        | `258A:010C`   | vendor collection, usage page `0xFF00`    |

The dongle and Bluetooth use the same 20-byte frames. The cable uses one large feature
report. On Windows every collection is a separate device. On macOS the vendor collection is
part of the keyboard device, so opening it needs the Input Monitoring permission, and the
keyboard's own key reports arrive on the same handle. f75morph never logs those.

## Settings block

The keyboard keeps a 128-byte settings block. f75morph reads only two bytes. Every other
byte is carried through unchanged.

| Offset  | Meaning                                                   |
| ------- | --------------------------------------------------------- |
| 14      | link the block was read over: `00` cable, `01` dongle, `02` Bluetooth |
| 27      | mode: `00` Windows, `01` Android, `02` Mac                |
| 126–127 | constant tail `5A A5`                                     |

Byte 27 holds the same setting as Fn+W, Fn+Q and Fn+E. It survives a power cycle
(_verified_). Mac mode swaps only the left Win and Alt keys and turns the F row into media
keys. Remaps stored in the keymap layers do not apply in Mac mode.

Bytes 14 to 27 are called the _mode chunk_: they hold both bytes above and travel as one
wireless chunk (below).

## Wireless frames (dongle and Bluetooth)

Every request and reply is an output or input report of 20 bytes:

| Byte | Content                                         |
| ---- | ----------------------------------------------- |
| 0    | report id `13`                                  |
| 1    | command                                         |
| 2    | chunk count                                     |
| 3    | chunk index                                     |
| 4    | payload length, at most 14                      |
| 5–18 | payload, zero-padded                            |
| 19   | checksum: sum of bytes 0–18, modulo 256         |

Requests are sent as `SET_REPORT(Output)`.

### Commands

| Command | Direction        | Meaning                                    |
| ------- | ---------------- | ------------------------------------------ |
| `44`    | host → keyboard  | read the settings block                    |
| `44`    | keyboard → host  | one chunk of the block                     |
| `04`    | host → keyboard  | write one chunk of the block               |
| `04`    | keyboard → host  | echo of a written chunk, byte for byte     |
| `0A`    | keyboard → host  | notice (see below)                         |

### Chunks

The block travels as 10 chunks: chunks 0 to 8 carry 14 bytes each, chunk 9 carries the
2-byte tail. Every chunk frame has count `0A` and its own index.

**Read.** The request is command `44`, count `01`, index `00`, no payload. The keyboard
ignores count and index and always answers with all 10 chunks (_verified_).

**Write.** One `04` frame per chunk, each echoed. The keyboard applies the written chunks
when the tail chunk (9) arrives; chunks it was not sent keep their value (_verified_ on the
dongle: writing chunk 1 alone changed nothing; chunk 1 plus the tail changed only byte 27,
and restoring gave a block identical to a backup). So a mode switch sends only chunk 1 and
chunk 9.

### Bluetooth loss

The keyboard sends the 10 reply chunks faster than a Bluetooth link carries them, and drops
the ones that do not fit:

- Windows: a different subset arrives each time, so a few requests complete the block.
- macOS: almost always only chunks 0, 1, 5 and 9 arrive, whatever the timing of the
  request. The whole block cannot be read there.

Chunk 1 is among the first two and arrives on every link, which is why mode reads and
writes move only the mode chunk. The tail's write echo is also often lost on Bluetooth; the
read-back after a write decides success.

### Notice

After an Fn shortcut changes a setting, the keyboard sends on its own:

```
13 0A 01 00 04 07 00 00 00 … 00 29
```

Command `0A`, payload `07`: "a setting changed". It carries no values and is the same for
every mode; read the mode chunk to learn the new state. The frames of our own reads and
writes arrive on the same channel.

The receiver sends two more notices on the same channel, whether or not the host spoke:

| Payload       | Meaning                                                              |
| ------------- | -------------------------------------------------------------------- |
| `02 01`       | the keyboard joined the receiver (e.g. switched back from Bluetooth) |
| `02 00`       | the keyboard left the receiver                                       |
| `05 xx yy`    | seen right after `02 01`; `xx` looks like the battery in percent (`5A` = 90), `yy` unknown. Unconfirmed, not used |

The receiver stays plugged in while the keyboard moves between links, so the OS raises no
device event; `02 01` is the only sign the keyboard is back.

## Cable

One feature report, id `06`, 520 bytes long.

**Read.** `SET_FEATURE` with header `06 84 00 00 01 00 80 00` and zeros, then `GET_FEATURE`
of report `06`. The block is at offset 8 of the answer. f75morph reads twice and requires
both reads to agree.

**Write.** `SET_FEATURE` with header `06 04 00 00 01 00 80 00` followed by the whole
128-byte block.

**Notice.** After an Fn shortcut the vendor collection sends the input report
`06 0A 07 00 10 00 00 00`: the wireless notice's command and payload under the cable's
report id (_verified_ on Windows).

## Keymap (known, not used)

The dongle also answers command `41` (read) and `01` (write) for the keymap: 128 keys of
4 bytes in 37 chunks, with the layer in the upper half of byte 4. Layers 0 to 3 are the
user layers. **Pages 4 and above are volatile working memory and must never be read or
written.** The Mac mode keymap is fixed in firmware and not reachable this way. f75morph
does not send these commands yet.

## Limits

- Back-to-back bulk reads on the dongle starved the link and made the keyboard drop keys.
  Pause between requests.
- A sleeping keyboard stays enumerated but does not answer; retry later.
- Switching the keyboard from Bluetooth to the dongle produces no OS device event while the
  dongle stays plugged in.
