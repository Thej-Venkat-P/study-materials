# Live video: Zoom and Twitch — the same camera, two opposite systems

**10 · System design › Case studies · Lesson 16** · ~120 min · Level: Core · Prerequisites: [video streaming platform](07_video_streaming_platform.md), [chat and messaging](05_chat_and_messaging.md), [CDN and edge](../01-fundamentals/05_cdn_and_edge.md), [APIs and WebSockets](../../02-core-cs/03-networking/07_apis_rest_grpc_graphql_websockets.md) · updated: 2027-01-02

## What you'll learn

- Explain why a **call** and a **broadcast** need different designs, although both are "live video".
- Connect two phones behind home routers: signalling, **STUN**, **TURN** and **ICE** in plain words.
- Calculate the bandwidth of **mesh**, **MCU** and **SFU** for 2, 5 and 20 people, and choose.
- Give each viewer the quality that fits, with **simulcast** and layers.
- Handle lost and late packets: why UDP, what a **jitter buffer** does, and when to send again.
- Bring a broadcast from 26 seconds of delay down to 3 with **low-latency HLS**.
- Say what end-to-end encryption takes away from the server, and what recording, clips and moderation need.

## Big picture

> **Try it first.** Take 45 minutes and a blank page. Choose one: "Design Zoom" or "Design Twitch". Then read on and compare. At the end, explain to yourself why the other one looks so different.

Think of a conversation at a kitchen table and of a radio station. At the table everybody may speak at any moment. If each word arrived three seconds late, people would talk at the same time and give up. At the radio station one person speaks, a million listen, and nobody knows or cares that the sound arrives three seconds later.

That is the difference between our two products:

| | Call (Zoom, WhatsApp) | Broadcast (Twitch) |
|---|---|---|
| Who sends? | everybody | one |
| Who receives? | 2 to some hundred | up to a million |
| Delay from camera to screen | **below about 200 ms** | 3 to 30 **seconds** are fine |
| A packet is lost | forget it, or repair it within 100 ms | send it again, there is time |
| Can a cache help? | no: each packet is for a few people, now | **yes**: everybody wants the same bytes |
| Servers keep | the state of each meeting | almost nothing per viewer |
| Transport | WebRTC over UDP | files over HTTP and a CDN |

**The delay decides everything.** With seconds of time you can cut the video into files, copy them around the world and repair all mistakes. With 200 ms you can do none of that. So ask for the allowed delay before you draw the first box.

**About real companies.** WhatsApp and Twitch have described parts of their systems, and we quote them with the year. Zoom calls its media servers [multi-media routers](https://library.zoom.com/admin-corner/architecture-and-design/bcdr-whitepaper.md) and publishes its bandwidth, but not its inner design. The design below is our own.

## 1. Requirements

**Questions you would ask first,** with the answers we assume:

| Question | Call | Broadcast |
|---|---|---|
| How many people? | 20 million users per day, 60 minutes each | 100,000 channels at the same time, 5 million viewers, both at peak |
| How large is one session? | usually 5, up to 1,000 people | usually 10 viewers, the largest 1 million |
| Which delay? | below 200 ms within a continent | about 3 s, because streamers answer the chat |
| From a browser too? | yes | watching: yes, without any installation |
| Recording? | if the host wants it | every stream can be watched later for 14 days |
| End-to-end encryption? | as an option | no, it's public |

**Functional requirements, call:** start and join by a link; video, voice, screen sharing; mute; see who speaks; record.

**Functional requirements, broadcast:** start a stream from a program such as OBS; watch in several qualities; chat; clips of 30 seconds; watch later; block forbidden content.

**Non-functional requirements**

- **Call:** voice survives 5 % packet loss. Joining takes less than 2 s. If a media server dies, the picture is back within 5 s.
- **Broadcast:** the first picture within 2 s; less than 0.5 % of the watching time is waiting; a stream survives a break of 30 s at the streamer.
- **Both:** a large event must not disturb the others.

**Out of scope:** telephone dial-in, backgrounds and filters, payment and advertising, recommendation of channels.

## 2. Estimates

One day ≈ 10⁵ s, peak = 3 × average, decimal units. Our streams:

| Stream | Bitrate | Used for |
|---|---|---|
| video, large (720p) | 1.5 Mbit/s | the person who speaks |
| video, medium (360p) | 0.5 Mbit/s | a few large tiles, weak connections |
| video, small (180p) | 0.15 Mbit/s | small tiles |
| voice | 0.04 Mbit/s | always |
| broadcast, from the streamer (1080p) | 6 Mbit/s | the source for everything |
| broadcast, to a viewer | 3 Mbit/s on average | as in [case 07](07_video_streaming_platform.md) |

**Calls**

| Quantity | Calculation | Result |
|---|---|---|
| Time in calls | 20 M × 60 min | 1.2 billion minutes per day |
| People in calls at the same time | 1.2 billion ÷ 1,440 min | 830,000, **2.5 million at peak** |
| Meetings at peak, 5 people each | 2.5 M ÷ 5 | 500,000 |
| Into our servers | 2.5 M × 2.19 Mbit/s (three video sizes and voice) | 5.5 Tbit/s |
| Out of our servers | 2.5 M × 2.07 Mbit/s (one large, three small, voice) | 5.2 Tbit/s |
| Media servers, 10 Gbit/s out each | 5.2 Tbit/s ÷ 10 Gbit/s | about **520**, plus reserve |
| Packets per server | 10 Gbit/s ÷ 8 ÷ 1,200 bytes | **1 million per second** |

**Broadcast**

| Quantity | Calculation | Result |
|---|---|---|
| From the streamers | 100,000 × 6 Mbit/s | 600 Gbit/s |
| To the viewers | 5 M × 3 Mbit/s | **15 Tbit/s** |
| From our servers to the CDN, if it answers 99 % | 1 % of 15 Tbit/s | 150 Gbit/s |
| Files of one channel, all five qualities | 10.5 Mbit/s × 3,600 s ÷ 8 | 4.7 GB per hour |

**What the numbers decide**

- **For calls, we pay for network, not for processors,** as long as the servers only pass packets on. One server handles a million packets per second. Even with many processor cores, only some microseconds remain for each packet. That excludes any work on the picture.
- **No call packet can be cached,** so 5.2 Tbit/s must leave *our* machines. For the broadcast, the CDN sends 99 %.
- **Most channels have almost no viewers.** 5 million viewers on 100,000 channels are 50 on average, and a few large channels have most of them. Converting every stream into five qualities would be the largest cost of the broadcast (6.7).

## 3. API

**Call.** Joining is one HTTP request. Then everything about the call (not the media) runs over a **WebSocket**, a connection on which both sides may send at any time:

```text
POST /v1/meetings                   → { meeting_id, join_url }
POST /v1/meetings/{id}/join         → { media_server: "fra-17", ice_servers: [ … ], token }

client → server   offer       { sdp }                     "these are my codecs, keys and addresses"
server → client   answer      { sdp }
both              candidate   { address, port, kind }     one more way to reach me
client → server   subscribe   [ { person: "ben", height: 720 }, { person: "chen", height: 180 } ]
server → client   speaker     { person: "ben" }
server → client   joined / left / muted
```

This exchange is called **signalling**. **SDP** (Session Description Protocol) is a text that lists codecs, keys and addresses. The pictures and the voice don't take this way.

**Broadcast.**

```text
POST /v1/channels/{id}/streams      → { ingest_url, stream_key }        the key is a password
POST /whip/{channel}                offer → 201, answer                 sending by WebRTC
GET  /live/{channel}/720p.m3u8      the list of the newest pieces       (HLS)
GET  /live/{channel}/720p/8124.3.m4s
POST /v1/channels/{id}/clips        { ends_at, length: 30 }
```

## 4. Data model

| Data | Where | Lives | If it gets lost |
|---|---|---|---|
| `meetings`: host, time, settings, who may enter | relational database | months | no meeting can start |
| `rooms`: participants, media server, keys' version | key–value store in memory, copied | as long as the call | running calls can't be repaired after a server failure |
| bandwidth estimates, who speaks now | memory of the media server | seconds | known again after seconds |
| `streams`: channel, state, started, ingest server | relational database | years | |
| `pieces`: stream, number, time, file | key–value store, and the HLS lists | 14 days | no replay |
| video files | object storage, CDN | 14 days | |
| `clips`: stream, from, to, title | relational database | years | |
| chat messages | partitioned by channel, newest 50 in memory | 14 days, for the replay | |

WhatsApp describes the same separation for its relay servers ([@Scale, 2024](https://atscaleconference.com/calling-relay-infrastructure-at-whatsapp-scale/)). Critical state, such as the participants and their addresses, is saved at every change. Short-lived state, such as bandwidth estimates, is saved rarely or never, because it costs only some quality for a moment.

## 5. High-level design

**The call: a star of connections**

```mermaid
flowchart TD
    A["Ana"] <-->|"media, UDP"| M["Media server (SFU)<br/>Frankfurt 17"]
    B["Ben"] <-->|"media, UDP"| M
    C["Chen"] <--> M2["Media server (SFU)<br/>Singapore 4"]
    M <-->|"each stream<br/>crosses once"| M2
    A -->|"join, signalling"| S["Signalling servers"]
    S --> R[("Rooms<br/>in memory")]
    S --> DB[("Meetings")]
    S -->|"choose a server<br/>near Ana"| P["Placement<br/>load per server"]
    M -->|"state changes"| R
    M -.->|"if the host wants it"| REC["Recorder"]
```

1. Ana opens the link. The signalling server checks the token and asks the placement service for a media server near her, with free capacity.
2. Ana and the media server exchange offer and answer, and find a working network path (6.1).
3. Ana sends her video in three sizes. The server passes to each participant what they asked for (6.3).
4. Chen sits in Singapore and has a server there. Between the two servers, each stream travels once.

**The broadcast: a river that becomes many**

```mermaid
flowchart TD
    O["Streamer, OBS"] -->|"RTMP or WHIP<br/>6 Mbit/s"| I["Ingest server<br/>near the streamer"]
    I -->|"private network"| T["Transcoder<br/>5 qualities"]
    T --> K["Packager<br/>pieces and lists"]
    K --> OR["Origin<br/>newest pieces in memory"]
    K --> OBJ[("Object storage<br/>replay, clips")]
    OR --> SH["Shield cache"]
    SH --> CDN["CDN, 200 places"]
    CDN -->|"HTTP, 3 Mbit/s each"| V["Viewers"]
    T -->|"one picture<br/>every 5 s"| MOD["Moderation"]
    V <-->|"chat, WebSocket"| CH["Chat servers<br/>case 05"]
```

One stream comes in, is converted once, and is then only *copied*. All viewers of a quality get the same files. That is why a CDN can carry a million of them.

## 6. Deep dives

Sections 6.1 to 6.6 are about the call, 6.7 to 6.10 about the broadcast.

### 6.1 How do two phones find each other?

Ana's phone has the address 192.168.1.5. So do millions of other phones: it is valid only inside her home. Her router has one public address and translates. This is **NAT** (Network Address Translation). Think of a house with a porter. Residents can send letters to the outside, and the porter notes who wrote to whom. If an answer comes, he knows the flat. If a stranger writes "to the lady with the phone", he throws the letter away. Ben has a porter too. So both can write, but nobody can receive the *first* letter.

Three tools solve it:

1. **STUN: "How do I look from the outside?"** The phone sends a packet to a small public server, which answers: "Your packet came from 84.10.20.30, port 50112." Now Ana knows her address on the street side.
2. **Hole punching.** Ana and Ben tell each other these addresses over the signalling server. Then both send at the same time. Ana's packet makes *her* porter note "she wrote to Ben's address". Ben's packet arrives a moment later and looks like an answer. Both doors are open.
3. **TURN: a relay.** Some porters use a new street address for each receiver, and some company networks forbid UDP. Then hole punching fails. A TURN server receives Ana's packets and passes them to Ben. It always works, but it costs bandwidth and sometimes a detour.

**ICE** (Interactive Connectivity Establishment, [RFC 8445](https://www.rfc-editor.org/rfc/rfc8445.html)) is the procedure that puts these together: collect all possible addresses (**candidates**), try all pairs, take the best one that works.

```mermaid
sequenceDiagram
    participant A as Ana
    participant S as Signalling server
    participant T as STUN and TURN server
    participant B as Ben
    A->>T: how do I look from the outside?
    T-->>A: 84.10.20.30, port 50112
    A->>S: offer: codecs, key, 3 candidates
    S->>B: a push wakes the phone, offer from Ana
    Note over B: it rings, Ben accepts
    B->>T: how do I look from the outside?
    T-->>B: 91.40.50.60, port 40007
    B->>S: answer: codecs, key, 3 candidates
    S->>A: answer
    A->>B: test packet, direct
    B->>A: test packet, direct
    Note over A,B: a direct pair works: use it
    A->>B: voice and video, encrypted
```

*Reading the diagram:* the signalling server sees offer and answer, but no voice. To make Ben's phone ring, it uses the same push service as the chat ([case 05](05_chat_and_messaging.md)).

**Direct or through a server?** For two people, direct is cheapest and fastest. But each side learns the other's address, which tells roughly where somebody lives. WhatsApp therefore offers a switch that [sends all calls through its servers](https://engineering.fb.com/2023/11/08/security/whatsapp-calls-enhancing-security/) (2023). In a group, or when our media server is one side of the connection, things are simpler. The server has a public address, so the phone only has to send first.

### 6.2 Mesh, MCU, SFU: calculate it

How do the streams of N people reach each other? There are three shapes:

```mermaid
flowchart TD
    subgraph SFU["SFU: pass packets on"]
        direction TB
        A3["Ana"] <-->|"1 up, 2 down"| X3["forward"]
        X3 <--> B3["Ben"]
        X3 <--> C3["Chen"]
    end
    subgraph MCU["MCU: one mixed picture"]
        direction TB
        A2["Ana"] <-->|"1 up, 1 down"| X2["decode, mix,<br/>encode"]
        X2 <--> B2["Ben"]
        X2 <--> C2["Chen"]
    end
    subgraph MESH["Mesh: everybody to everybody"]
        direction TB
        A1["Ana"] <-->|"2 up, 2 down"| B1["Ben"]
        B1 <--> C1["Chen"]
        A1 <--> C1
    end
```

- **Mesh:** no server. Everybody sends their stream to each of the others.
- **MCU** (Multipoint Control Unit): the server opens all streams, draws one picture with all faces, and sends this picture to everybody.
- **SFU** (Selective Forwarding Unit): everybody sends *once*, and the server copies the packets to the others, without opening them.

We calculate with one quality first, 1.5 Mbit/s video + 0.04 voice = 1.54 Mbit/s per stream:

```python
def one_quality(n, s=1.54):
    """Mbit/s per person (up, down) and for the server (in, out)."""
    return {"mesh": ((n - 1) * s, (n - 1) * s, 0, 0),
            "MCU": (s, s, n * s, n * s),
            "SFU": (s, (n - 1) * s, n * s, n * (n - 1) * s)}


print("people  shape   each up  each down  server in  server out")
for n in (2, 5, 20):
    for shape, (up, down, s_in, s_out) in one_quality(n).items():
        print(f"{n:>6}  {shape:<6}{up:>9.1f}{down:>11.1f}{s_in:>11.1f}{s_out:>12.1f}")
```

```text
people  shape   each up  each down  server in  server out
     2  mesh        1.5        1.5        0.0         0.0
     2  MCU         1.5        1.5        3.1         3.1
     2  SFU         1.5        1.5        3.1         3.1
     5  mesh        6.2        6.2        0.0         0.0
     5  MCU         1.5        1.5        7.7         7.7
     5  SFU         1.5        6.2        7.7        30.8
    20  mesh       29.3       29.3        0.0         0.0
    20  MCU         1.5        1.5       30.8        30.8
    20  SFU         1.5       29.3       30.8       585.2
```

**What just happened:** with two people all shapes are equal for the users, so take the direct way without a server. With five, the mesh needs 6.2 Mbit/s *up*, more than many home and mobile connections can send all the time. And the phone must send (and often encode) four times. With 20 it's impossible. The MCU looks perfect in this table. The SFU needs 29.3 Mbit/s down for each person, which is too much as well.

So why does nearly everybody use the SFU? Because the table hides two things:

| | MCU | SFU |
|---|---|---|
| Work in the server | decode 20 streams, draw, encode at least one new one | copy packets |
| Extra delay | wait for complete pictures, decode, mix, encode: assume 50 to 100 ms | 1 to 2 ms |
| Layout | the same for all, or one more encoding per layout | each screen arranges its tiles freely |
| End-to-end encryption | impossible, the server must see the pictures | possible |
| People per machine | tens to a few hundred | thousands |

And the SFU's weak point, the download, has an elegant repair. That's the next section.

*Decision:* two people: direct, with TURN as the fallback. More: SFU. We use an MCU only where a *single* picture is needed: for a recording with a layout, for telephone participants (voice only), and for streaming a meeting to a broadcast.

### 6.3 Each viewer gets the size that fits

Ben's screen shows Ana large and 18 others as small tiles. He doesn't need 18 large pictures. Chen's phone is on a slow train. But Ana's camera makes *one* picture. Who makes the small one? Not the server: that would cost a processor and the encryption. So Ana's phone does it.

**Simulcast:** the phone encodes the picture three times, in 720p, 360p and 180p, and sends all three: 1.5 + 0.5 + 0.15 + 0.04 (voice) = **2.19 Mbit/s up**. The SFU chooses for each receiver which one to pass on.

Now calculate the download again, for a view with one large picture, small tiles for the others (at most 24 on the screen), and the voices of the three loudest:

| People | Each up | Each down | Server out | Before, with one quality |
|---|---|---|---|---|
| 2 | 2.19 | 1.54 | 3.1 | 3.1 |
| 5 | 2.19 | 2.07 | 10.3 | 30.8 |
| 20 | 2.19 | **4.32** | **86.4** | 585.2 |
| 100 | 2.19 | **5.22** | 522 | |
| 1,000 | 2.19 | **5.22** | 5,220 | |

For 20 people: 1.5 + 18 × 0.15 + 3 × 0.04 = 4.32 Mbit/s. **From 26 people on, the download doesn't grow any more,** because a screen has room for one large picture and 24 tiles. What nobody looks at isn't sent. This is why the client tells the server what is on its screen (`subscribe`), and why a meeting with 1,000 people is possible at all. Zoom's published numbers have the same size: for a group meeting in 720p it recommends [2.6 Mbit/s up and 1.8 down](https://library.zoom.com/admin-corner/network-management/quality-of-service-and-network-best-practices-explainer/calculating-bandwidth-usage-for-zoom-meetings-and-phone.md), for a full-screen speaker (read in January 2027).

And if nobody subscribes to Ana's large picture, the server tells her phone to stop encoding it. That saves battery.

**Layers instead of copies.** With **SVC** (Scalable Video Coding) the phone sends *one* stream built like an onion: a base layer with a small picture, and further layers that add detail. The server drops the outer layers for weak receivers. That needs less upload than three copies, but not every codec and phone supports it. Even without SVC, layers in *time* are common: drop every second picture, and 30 pictures per second become 15.

**What fits into Ben's connection?** The SFU measures it: it knows when packets were sent, and the receiver reports when they arrived. If the gaps grow, a queue is building up somewhere, so send less. Ben's train leaves him 1 Mbit/s. The server spends it in this order:

| Priority | Stream | Cost | Left of 1.00 |
|---|---|---|---|
| 1 | three voices | 0.12 | 0.88 |
| 2 | the speaker, in 360p instead of 720p | 0.50 | 0.38 |
| 3 | two small tiles | 0.30 | 0.08 |
| | the other 16 tiles | show a still picture | |

**What just happened:** voice first. People accept a bad picture, but they leave a call in which words are missing.

**A detail that people forget: switching needs a keyframe.** Most video pictures only describe what has changed. If the server switches Ben from 180p to 720p in the middle, his phone can't decode the first 720p pictures, because their base is missing. So the server asks Ana's phone for a **keyframe** (a complete picture) in 720p and switches exactly there. A keyframe is many times larger than a normal picture. If ten people join at once, one request to Ana must be enough for all ten, not ten requests.

WhatsApp uses these ideas in its relays, as its engineers [described in 2024](https://atscaleconference.com/calling-relay-infrastructure-at-whatsapp-scale/): devices on good networks send a high and a low bitrate, and the server decides with the subscriptions and the bandwidth estimates who gets which.

### 6.4 Late is the same as lost

**Where do the 200 ms go?** The [ITU's recommendation G.114](https://www.itu.int/rec/T-REC-G.114-200305-I) says that most uses aren't affected much if the way from mouth to ear takes less than 150 ms, and that 400 ms shouldn't be exceeded. Our budget within one continent:

| Step | Time |
|---|---|
| camera or microphone, encoding | 30 ms |
| network to the SFU | 25 ms |
| SFU | 2 ms |
| network to the receiver | 25 ms |
| jitter buffer | 40 ms |
| decoding, screen or speaker | 30 ms |
| **Sum** | **about 150 ms** |

With one ocean in between, one network part needs 75 ms instead of 25: about 200 ms.

**Why UDP?** TCP promises that everything arrives in the right order. If one packet is lost, TCP holds back all later packets until the missing one has been sent again. That takes at least one round trip, 50 ms here, 150 ms over an ocean. For this time the voice stops, although newer packets are already there. **UDP** delivers what it has. The application decides if a hole matters.

**The jitter buffer.** Packets leave every 20 ms, but they don't arrive every 20 ms. Some wait longer in a router. This variation is called **jitter**. If we played each packet on arrival, the voice would stutter. So the receiver waits a fixed time D after the sending before it plays a packet. Eight packets and their real travel times:

| Packet | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | Lost |
|---|---|---|---|---|---|---|---|---|---|
| Travel time in ms | 50 | 55 | 48 | **95** | 60 | 52 | **70** | 50 | |
| D = 60 ms | ok | ok | ok | late | ok | ok | late | ok | 2 of 8 |
| D = 80 ms | ok | ok | ok | late | ok | ok | ok | ok | 1 of 8 |
| D = 100 ms | ok | ok | ok | ok | ok | ok | ok | ok | 0 |

**What just happened:** a packet that comes after its moment is useless, as if it had been lost. A larger buffer saves packets and adds delay for *every* word. So the buffer adapts: it grows when the network is restless and shrinks when it's calm. To shrink, it plays the voice a few percent faster, which nobody notices.

**How much damage does a loss do?** At 1.5 Mbit/s and 30 pictures per second, one picture has 6,250 bytes, so 6 packets. If 2 % of the packets are lost, the chance that a picture is complete is 0.98⁶ = 89 %. So 11 % of the pictures are damaged, 3.4 per second. And later pictures build on them. Four repairs:

| Repair | How | When |
|---|---|---|
| hide it | the voice codec fills 20 ms with a guess | always, for single voice packets |
| ask again (**NACK**) | the receiver reports the missing number, the SFU sends it from its memory | round trip to the SFU clearly shorter than the buffer |
| send more (**FEC**, forward error correction) | one extra packet for every five; any one of the six may get lost | long distances, where asking takes too long |
| start again | ask the sender for a keyframe | after a long interruption |

With one repetition the chance that a packet is missing falls from 2 % to 0.04 %, and only 0.07 pictures per second are damaged. Notice who answers: the **SFU**, 25 ms away, not Ana's phone on the other side of the world. WhatsApp's relays keep [a few seconds of media](https://atscaleconference.com/calling-relay-infrastructure-at-whatsapp-scale/) for this.

### 6.5 Who is speaking, and where is the server?

**Active speaker.** The SFU passes on only the three loudest voices. Otherwise 1,000 microphones would be 40 Mbit/s of noise. It can't listen, because that would mean decoding. So each phone writes the volume into the header of every voice packet ([RFC 6464](https://www.rfc-editor.org/rfc/rfc6464.html)). The server compares numbers.

A simple "loudest wins" jumps to everybody who coughs. Our rule: a new speaker must be louder than the old one for 300 ms, and the large picture stays for at least 2 seconds. The voice itself is passed on at once; only the picture waits.

**Three continents.** Five people in Frankfurt and five in Singapore, with one server in Frankfurt. When two people in Singapore talk to each other, each word travels to Europe and back: 150 ms only for the way. So each region gets its own SFU, and the servers are connected with each other (**cascade**). People talk to the near one. Between the servers, each stream travels once, and only in the sizes that somebody on the other side is watching.

Calculate the traffic over the ocean for 10 + 10 people. With one server: 10 people × (2.19 up + 4.32 down) = 65 Mbit/s. With two: at most 20 streams × 2.19 = 44 Mbit/s, and usually much less, because most people are only small tiles on the other side.

**A media server dies.** Its memory knew everything about the running calls. The phones notice after 2 seconds without packets and ask the signalling server for a new media server. The new one reads the participants from `rooms`, and all phones connect again and send a keyframe. That takes 3 to 5 seconds. Bandwidth estimates and the current speaker are lost and come back by themselves.

**New software versions** are harder than failures, because they happen every week. A server that should be replaced gets no new meetings. After two hours most of its meetings have ended, and the rest are moved as if the server had failed, one meeting after the other.

### 6.6 Encryption that the server can't open, and recording

Media in WebRTC is always encrypted, but only **from hop to hop**: Ana's phone to the SFU, the SFU to Ben. The server holds both keys. It *could* look inside.

**End-to-end encryption (E2EE)** adds an inner envelope. The phone encrypts each encoded picture with a key that only the participants have, and then sends it through the normal hop encryption. Outside the inner envelope stays what the SFU needs: whose stream it is, which size, which number, whether it is a keyframe, how loud the voice is. [RFC 9605 (SFrame, 2024)](https://www.rfc-editor.org/rfc/rfc9605.html) standardises such an envelope.

An SFU can work with it, an MCU can't. That's one more reason for section 6.2.

**The difficult part is the key.** If Chen leaves, he must not understand what is said afterwards. So every change of the group needs a new key. WhatsApp's [white paper (version of October 2026)](https://www.whatsapp.com/security/WhatsApp-Security-Whitepaper.pdf) describes it: when somebody joins or leaves, the server selects one participant. This phone creates a new random key and sends it to each of the others, one by one, over their existing encrypted sessions. The old key stays valid for up to 5 seconds, so that the sound doesn't break.

How many messages is that? If a call grows one by one to 32 people ([WhatsApp's limit](https://blog.whatsapp.com/improved-calling-on-whatsapp) when it was announced in 2022), about 500 key messages are sent in total (1 + 2 + … + 31). Fine. For a meeting with 1,000 people it would be 500,000. Large groups use **MLS** (Messaging Layer Security). It arranges the members in a tree, so that a change touches about log₂(1,000) = 10 keys instead of 1,000. Discord [chose MLS](https://discord.com/blog/meet-dave-e2ee-for-audio-video) for its calls for this reason (2024).

**What you lose:** everything that the server would do with the content. Zoom's list for end-to-end encrypted meetings: no [cloud recording, live transcription, live streaming or AI features](https://www.zoom.com/en/blog/post-quantum-encryption-zoom-meetings/), and nobody can join by phone or web app (as of January 2027). So it's a choice per meeting, not a default that costs nothing.

**What the server still knows:** who talks to whom, when, for how long, and from which address.

**Recording.** The recorder joins the meeting like an invisible participant, and everybody sees a red dot. It has two options:

- *Store each stream as it is,* and create the finished video after the meeting. Cheap during the call, and a layout can be changed later. If 5 % of the 6 million meetings per day (40 minutes each) are recorded at 1.5 Mbit/s, that is 300,000 × 450 MB = 135 TB per day.
- *Mix live,* as an MCU. Needed if the meeting is streamed at the same time.

We store first and mix later, with the workers of [case 07](07_video_streaming_platform.md). With E2EE, only a participant's own device can record.

### 6.7 The broadcast begins: ingest and transcoding

Now change sides: one person sends, and we have seconds.

**The way in.** The streamer's program connects to a server nearby:

| Protocol | In short | Good | Weak |
|---|---|---|---|
| **RTMP** | from the time of Flash, over TCP | every program speaks it | a lost packet stops everything behind it; old codecs |
| **SRT** | UDP, sends lost packets again within a chosen time | bad connections, television trucks | not in browsers |
| **WHIP** ([RFC 9725](https://www.rfc-editor.org/rfc/rfc9725.html), March 2025) | WebRTC, started by one HTTP request | works from a browser, very small delay | newer, less common |

Twitch described its way in 2022: nearly a hundred [points of presence](https://blog.twitch.tv/en/2022/04/26/ingesting-live-video-streams-at-global-scale) accept the streams and send them over a private network to a few origin data centres, which convert them. A routing service decides for each stream which data centre has free transcoders. Before that, each location was tied to one data centre, and each data centre had to be built for the peak of its own region. The evening moves around the earth, so shared capacity is much smaller than the sum of all peaks.

**When the streamer's connection breaks,** we don't end the stream. The channel keeps its state for 30 seconds, viewers see the last picture or a sign, and a reconnect with the same key continues the numbering of the pieces.

**Transcoding can't wait.** In case 07 a video could be cut into parts, and 100 machines worked at the same time. Here the next second doesn't exist yet. Each quality must be made at least as fast as real time, and a machine that is 5 % too slow is hopelessly behind after ten minutes. So leave reserve, and move the channel to another machine before it falls behind.

**Is it worth it for 10 viewers?** Assume that one machine converts 20 channels into all five qualities.

- All 100,000 channels: 5,000 machines.
- Only the largest 10 %: 500 machines. The others are only repackaged: everybody gets the original 6 Mbit/s, and who has a slow connection can't watch.

This was a real limit: in 2021 Twitch's engineers said that [only 2 to 3 %](https://blog.twitch.tv/en/2021/10/25/low-latency-high-reach-creating-an-unparalleled-live-video-streaming-network-at-twitch/) of the channels had got transcoding in earlier years, until they built their own hardware transcoder. The second way out: let the *streamer's* graphics card produce several qualities and send them all ([Twitch, 2024](https://blog.twitch.tv/en/2024/01/08/introducing-the-enhanced-broadcasting-beta)). You know this trick already. It is simulcast.

*Decision:* repackage at the start. As soon as a channel has more than 20 viewers, or one viewer with a slow connection, start the transcoder. The viewers notice nothing, because the new qualities simply appear in the list.

### 6.8 From 26 seconds to 3

Viewers get the video as HLS: a **list** (playlist) of short files, which the player asks for again and again. [Case 07](07_video_streaming_platform.md) explains lists, segments and the choice of quality. Here we look only at the delay. Where does it come from?

| Step | Segments of 6 s | Segments of 2 s | Low latency, parts of 1/3 s |
|---|---|---|---|
| encode at the streamer, upload | 1 s | 1 s | 1 s |
| transcode | 1 s | 1 s | 0.5 s |
| the piece must be complete before it appears in the list | 0 to 6 s | 0 to 2 s | 0 to 0.33 s |
| list and piece travel through the CDN | 0.5 s | 0.5 s | 0.2 s |
| distance from the end that the player keeps | **18 s** | **6 s** | **1 s** |
| **Sum** | **20.5 to 26.5 s** | **8.5 to 10.5 s** | **2.7 to 3 s** |

The largest number is the last one. The [HLS specification](https://datatracker.ietf.org/doc/draft-pantos-hls-rfc8216bis/) demands a distance of at least *three segment lengths* to the end of the list, so that a late file doesn't stop the picture. So shorter pieces help twice. But a segment should begin with a keyframe, and keyframes are large. Segments of a third of a second would consist of little else.

**Low-latency HLS separates the two jobs.** The segment still has 4 to 6 seconds and one keyframe at its start. But it is published in small **parts** while it's still being produced. A player that joins starts at a part with a keyframe. A player that is already running takes each part as it comes, and should stay three *parts* behind.

Two more tricks are needed. If the player asked "is there something new?" three times per second, most answers would be "no", and each question costs time. So:

- **The blocking request.** The player asks for the list that contains part 3 of segment 8124, *before it exists*. The server doesn't answer "no". It keeps the request open and answers in the moment the part appears.
- **The preload hint.** The list already names the *next* part. The player requests it in advance, and the bytes flow as soon as they exist.

```mermaid
sequenceDiagram
    participant K as Packager
    participant E as CDN server
    participant P as Players (5,000 here)
    P->>E: list with segment 8124, part 3, please
    E->>K: the same question, once
    Note over E,P: 5,000 requests wait for one answer
    K->>K: part 3 is ready
    K-->>E: list, names part 4 as the next one
    E-->>P: list, to all 5,000
    P->>E: part 3
    E->>K: part 3, once
    K-->>E: part 3
    E-->>P: part 3, to all 5,000
    P->>E: list with part 4, please
```

*Reading the diagram:* the delay between "ready" and "arrives" is one trip through the network, without any asking and waiting. And the CDN server turns 5,000 equal requests into one. This is called **request collapsing**, and without it a live stream would knock over its own origin.

**What does it cost?** For one channel with a million viewers:

| | Requests by the viewers | Requests at the origin |
|---|---|---|
| 6 s segments | 1 M × 2 ÷ 6 s = 333,000/s | small |
| parts of 1/3 s | 1 M × 2 × 3 = **6 million/s** | 200 places × 5 qualities × 6 = 6,000/s, and a shield in between reduces them further |

Eighteen times more requests for 20 seconds less delay. For a football match without a chat, that's wasted money. For a streamer who answers the chat, it's the product. Twitch tells the same story: [from 15 seconds to 10, and then to 3](https://blog.twitch.tv/en/2021/10/25/low-latency-high-reach-creating-an-unparalleled-live-video-streaming-network-at-twitch/) with its own low-latency HLS (2021).

**Could we send the broadcast by WebRTC, with a tree of SFUs?** One server feeds 1,000 others, each feeds 1,000 viewers: 1,001 servers reach a million people with less than half a second of delay. It works. But each viewer needs a connection with its own state, encryption and bandwidth estimate. Ordinary CDN caches can't help, and a lost packet is a hole in the picture. Products exist for the middle ground. Amazon's IVS, which uses Twitch's technology, offers a ["real-time" mode](https://docs.aws.amazon.com/ivs/latest/RealTimeUserGuide/what-is.html) with under 300 ms, up to 12 people on the stage and [10,000 viewers by default](https://docs.aws.amazon.com/ivs/latest/RealTimeUserGuide/service-quotas.html) (January 2027). Auctions and betting need that. A protocol for both worlds, Media over QUIC, is [still a draft](https://datatracker.ietf.org/doc/draft-ietf-moq-transport/) at the IETF (January 2027).

### 6.9 Chat and moderation

**A chat with 200,000 viewers** is exercise 4 of [case 05](05_chat_and_messaging.md), and the solution there is our design. In short: 100 messages per second × 200,000 viewers would be 20 million deliveries per second. So the connection servers collect one second of messages into one packet per viewer, show at most about 20 messages per second, and store nothing per viewer.

Two things are new here.

**Chat is faster than the picture.** A goal is scored. The fans in the stadium write "GOAL" at once, and a viewer with 20 seconds of delay reads it before the shot. Each message therefore carries a time, and the player knows which moment of the video it is showing. With a large delay, show the chat with the same delay. With 3 seconds, leave it.

**Filter before, not after.** A message is checked in three steps: fixed rules (blocked words, links, too many per minute) in the connection server within a millisecond; a small model within 50 ms; and doubtful ones go to the moderators of the channel, who release or reject them. Once a message is on 200,000 screens, a "delete" command helps only a little. It is sent anyway, and the apps remove the line.

**The picture needs a check too.** One picture every 5 seconds from 100,000 channels is 20,000 pictures per second for a classifier. New accounts are checked more often, old channels with a good history less often. If a stream must be stopped, three things have to happen: end the ingest, remove the list, and delete the newest pieces from the CDN. What the players already have in their buffer will still be shown, 3 seconds with low latency and 18 with classic HLS. Large events with known risks add 30 seconds of delay on purpose, so that a person can press a button in time.

### 6.10 Clips, replay, and a guest on the stage

**Replay costs almost nothing extra.** The pieces exist anyway. The live list shows the newest ones. A second list, which only grows, shows all of them: that is the replay, available from the first minute.

**A clip is a pair of times.** "The last 30 seconds" points to five existing segments. The clip is ready at once, without any conversion. Only if it's watched often, or cut at exact moments, a worker makes an own small file from it. And a clip keeps its segments alive: the cleaning job after 14 days must skip segments that a clip still needs.

**The streamer invites a viewer onto the stage.** Now both worlds meet. Streamer and guest talk in a call, over an SFU with 150 ms. An MCU joins as an invisible participant, mixes both into one picture, and sends this picture into the ingest like any other stream. A million people watch it 3 seconds later. The same bridge turns a Zoom meeting into a public stream.

## 7. Failure modes and operations

| What breaks | What people notice | How we notice | What the system does |
|---|---|---|---|
| Media server dies | the call freezes for 3 to 5 s | phones report "no packets" | new server, state from `rooms` |
| Signalling servers down | running calls continue, nobody can join | join errors | other region; media doesn't depend on it |
| Ana's upload is too weak | her picture gets smaller, then only voice | bandwidth estimate | drop the large size first, voice last |
| TURN servers full | some people can't connect at all | share of failed ICE attempts | more servers. People in strict company networks are hit first |
| Midnight on New Year's Eve | joining takes longer | rate of new calls | running calls first: refuse or delay *new* ones |
| Transcoder too slow | only the original quality | pieces finished later than real time | move the channel, drop 1080p |
| One CDN place down | some seconds of waiting | error rate per place | the player has a second address in the list |
| The origin of one channel dies | the picture stops | no new piece for 2 s | the second origin gets the same pieces all the time |

Protecting running calls is also WhatsApp's [rule under overload](https://atscaleconference.com/calling-relay-infrastructure-at-whatsapp-scale/): running calls go before new ones, and one-to-one calls before group calls.

**Watch for calls:** time to join, share of failed connections, packet loss and delay per network provider, seconds of frozen picture per minute, share of calls that go through TURN. **For broadcasts:** delay from camera to screen (write the time into the video), waiting time per hour, age of the newest piece at the origin, hit ratio. Averages hide the pain. Look at the worst 5 % of the calls.

**Test with bad networks.** Every version runs automatic calls with 5 % loss, 100 ms of jitter and a change from Wi-Fi to mobile in the middle. In the office everything works.

## 8. Trade-offs

| Decision | Alternative | Why this one | When you'd switch |
|---|---|---|---|
| two systems for call and broadcast | one for both | the delay allows a CDN for one of them | small audience and real interaction: SFU for everybody |
| direct connection for two people | always through our servers | no cost, shortest way | privacy of addresses, bad direct routes |
| SFU | MCU | cheap, fast, encryption possible | weak devices, telephone, one fixed picture |
| simulcast | SVC | works with every codec and phone | all clients support a layered codec |
| ask again at the SFU | always send extra packets (FEC) | costs only when something is lost | long distances, radio links with many losses |
| E2EE as an option | always | recording and transcripts need the content | private messengers |
| LL-HLS | classic HLS | the streamer answers the chat | films, sport without interaction |
| transcode only channels with viewers | all channels | 500 machines instead of 5,000 | own hardware makes it cheap |

## Visualize it

One camera, three receivers. Follow what the SFU does with Ana's three sizes:

```mermaid
flowchart LR
    A["Ana's phone<br/>encodes 3 times"] -->|"720p · 1.5"| S{"SFU<br/>chooses,<br/>never decodes"}
    A -->|"360p · 0.5"| S
    A -->|"180p · 0.15"| S
    A -->|"voice · 0.04"| S
    S -->|"720p + voice"| B["Ben, laptop<br/>Ana fills the screen"]
    S -->|"360p + voice"| C["Chen, phone in a train<br/>1 Mbit/s"]
    S -->|"180p + voice"| D["Dora, 20 tiles<br/>on the screen"]
    S -.->|"packet 4711<br/>again"| C
    B -.->|"subscribe: Ana, 720"| S
```

*Reading the diagram:* numbers are Mbit/s. Ana uploads 2.19 once, whether three or three hundred people watch. Every decision is made per receiver, and it is always the same one: which of the existing packets do I pass on? That is the whole secret of a server that handles a million packets per second.

## Common mistakes

- **Designing "live video" without asking for the delay.** → First question: may it be 3 seconds, or must it be 200 ms?
- **Video through the WebSocket.** It runs over TCP, and one lost packet stops everything. → WebSocket for signalling, UDP for media.
- **Mesh "because it needs no server".** At 5 people everybody uploads four times. → Direct for two, SFU for more.
- **Forgetting TURN.** In the office all works, and customers in company networks can't join. → Plan relays, and measure how many calls use them.
- **Sending all 20 streams in full quality.** → The client says what is on the screen, and the SFU sends only this.
- **A large jitter buffer "to be safe".** Every word gets later. → Let it adapt.
- **Counting on the CDN in a call.** → Nobody else wants these packets. A CDN only helps when many people want the same bytes.
- **Promising cloud recording and end-to-end encryption together.** → One excludes the other.

## Interview corner

**Q1. You designed Zoom for 20 people. Now a company wants an all-hands meeting with 10,000. What changes?**

<details><summary>Answer</summary>

First I ask who speaks. In such a meeting perhaps 10 people do, and 9,990 listen. So it's a broadcast with a small call on the stage. The ten are in an SFU. For the others I have two ways. If questions are asked live, a tree of SFUs: about 10 servers with 1,000 listeners each, who have no upload. If a delay of 3 seconds is fine, I mix the stage into one stream and use LL-HLS. A listener who gets the word moves from the audience to the stage, and the app changes from one connection to the other.
</details>

**Q2. Users complain: "the voice is fine, but the picture freezes for a second whenever somebody joins." What do you suspect?**

<details><summary>Answer</summary>

Keyframes. The new person needs a complete picture from everybody, so the SFU asks all senders for one. A keyframe is many times larger than a normal picture, and 20 of them at once fill a weak download, so packets get lost or late. I would check whether several requests are merged into one, limit a sender to one keyframe per second, send the newcomer the small size first, and spread the large ones over some hundred milliseconds.
</details>

**Q3. Why not simply use LL-HLS with even smaller parts for calls?**

<details><summary>Answer</summary>

Even with parts of 100 ms the player keeps three parts of distance, the server needs a complete part before it can send it, and HTTP runs over TCP or QUIC streams that wait for lost packets. In sum I'd be near one second, and a conversation needs 200 ms. Also there is no gain: the strength of HLS is that a CDN copies the same file for many people. In a call with five people, nothing is wanted by many.
</details>

**Q4. How does the SFU know how much bandwidth a receiver has?**

<details><summary>Answer</summary>

It numbers its packets and remembers when it sent them. The receiver reports the arrival times several times per second. If the gaps between the arrivals are larger than between the departures, a queue is growing on the way, so the connection is full, even before packets get lost. Then the SFU sends less. If all is calm, it tries a bit more, for example with repeated packets as a test. It doesn't throw the extra quality at the user before the test has worked. The estimate lives only in memory, and after a failover it starts carefully again.
</details>

**Q5. Your broadcast has 1 million viewers. The streamer's origin server fails. What do they see?**

<details><summary>Answer</summary>

In the best case nothing. The ingest sends the stream to two transcoders in two data centres all the time for large channels. Both cut at the same moments and use the same numbers, because both follow the timestamps in the stream. If the first origin has no new piece for a second or two, the shield asks the second one for the same number. The players have about a second of reserve with LL-HLS, so some will show a short pause. Classic HLS has 18 seconds of reserve and hides it completely. So low delay costs not only requests but also safety.
</details>

**Q6. Is WhatsApp calling your SFU design?**

<details><summary>Answer</summary>

Close to it, as far as it is published. In their 2024 talk the relays run in thousands of places of Meta's network, carry well over a billion calls per day, can't see the media because of end-to-end encryption, and therefore can't convert it. They choose between two sizes that the sender provides, use subscriptions, find the speaker only by volume, and repeat lost packets from a short memory. One difference: my design assigns a meeting to one SFU per region. They spread the participants of one call over several containers.
</details>

## Exercises

### Exercise 1 — a school lesson (easy)

An online school has lessons with 1 teacher and 30 pupils. The teacher's video is large (1.5 Mbit/s). Pupils see only the teacher, and hear whoever speaks. The teacher sees all 30 pupils as small tiles (0.15). Calculate the upload and download for teacher and pupil, and the traffic of the server. Voice 0.04, at most three voices at a time.

<details><summary>Solution</summary>

- **Pupil:** up 0.15 + 0.04 = **0.19 Mbit/s** (only the small size is needed, so simulcast is off). Down 1.5 + 3 × 0.04 = **1.62 Mbit/s**.
- **Teacher:** up 1.5 + 0.04 = 1.54, if all pupils can receive the large size. With simulcast for weak connections, 2.19. Down 30 × 0.15 + 0.12 = **4.62 Mbit/s**.
- **Server:** in 30 × 0.19 + 2.19 = 7.9 Mbit/s, out 30 × 1.62 + 4.62 = **53.2 Mbit/s**.

A server with 10 Gbit/s carries about 190 such lessons. Knowing the roles makes the design cheaper than the general meeting: nobody sends a picture that nobody looks at.
</details>

### Exercise 2 — calculate the buffer (medium)

Voice packets leave every 20 ms. Ten packets need these times on the way: 40, 42, 41, 90, 75, 58, 43, 40, 120, 44 ms. (a) How many packets are late with D = 60 and D = 90 ms? (b) The team wants at most 10 % late packets. Which D do you choose, and what does it cost? (c) Would asking again help, if the round trip to the SFU is 50 ms?

<details><summary>Solution</summary>

(a) D = 60: the packets with 90, 75 and 120 are late, 3 of 10. D = 90: only the one with 120, 1 of 10 (90 arrives exactly in time).

(b) D = 90 ms. It costs 30 ms more delay than 60 for every word. In our budget the sum goes from 150 to about 180 ms. Still good.

(c) Asking again helps against *lost* packets, not against late ones. When does the receiver notice that a packet is missing? When the next one arrives, about 20 ms after the expected time. Plus 50 ms for question and answer: about 70 ms after the normal arrival at 40 ms, so at 110 ms. With D = 90 it's too late. Here FEC is better, or hiding the gap.
</details>

### Exercise 3 — the delay of a competitor (medium)

A competitor streams with segments of 4 seconds and classic HLS. Encoding and upload take 1 s, transcoding 1 s, the CDN 0.5 s. (a) Calculate the delay. (b) They change to low-latency HLS with parts of 0.5 s, and transcoding takes 0.5 s. What is the new delay? (c) How many times more requests does a viewer send?

<details><summary>Solution</summary>

(a) 1 + 1 + (0 to 4) + 0.5 + 3 × 4 = **14.5 to 18.5 s**.

(b) 1 + 0.5 + (0 to 0.5) + about 0.2 + 3 × 0.5 = **3.2 to 3.7 s**. The distance of the player shrinks from 12 to 1.5 s, and that is most of the gain.

(c) Before: one list and one segment every 4 s, 0.5 requests per second. Now: one list and one part every 0.5 s, 4 per second. **Eight times** more. The bytes stay about the same.
</details>

### Exercise 4 — recording in spite of E2EE (medium)

A hospital wants calls that the provider can't read, *and* a recording of each call in the patient's file. Propose a design, and say honestly what has changed.

<details><summary>Solution</summary>

The provider can't record. But the hospital can take part as a participant.

- **A recording client of the hospital** joins the call on a machine that the *hospital* runs. It gets the key like every member, is visible in the list of participants, and everybody has to agree before it starts.
- It stores the streams encrypted with a key of the hospital, and hands them over to the patient's file.
- The provider runs the SFU as before, and sees nothing but packets.

What has changed: "only the people in the call can read it" has become "the people in the call and the hospital". End-to-end encryption protects the way, not the ends. The recording is a new end, and its storage needs access rules, a deletion date and a log of who opened it.

An alternative is the recording on the doctor's device. It's simpler, but the file then lies on a laptop until it has been uploaded.
</details>

### Exercise 5 — watch together (hard)

"Watch party": six friends see the same film, each on their own device, and talk about it by video call. If Ana pauses, it pauses for all. Nobody should laugh earlier than the others. Design it from the parts of this lesson.

<details><summary>Solution</summary>

**Two systems side by side.** The film is a recorded video: HLS from the CDN, high quality, each device loads it for itself. The call is an SFU with six people. Don't send the film through the call: it would get the quality of a call, and the rights holders wouldn't allow it.

**The common clock.** The party has a small state on the signalling server: `{ playing: true, position: 1,204.5 s, at: server time T }`. Each device calculates: position now = 1,204.5 + (server time − T). Each device knows the difference between its clock and the server clock from a few measured round trips.

**Correcting.** If a device is 100 ms off, nobody notices. Between 0.1 and 1 s: play 3 % faster or slower until it fits, which takes up to half a minute for one second. Above 1 s: jump.

**Pause.** Ana's command goes to the server, which decides the order if two people press at the same time, and sends the new state with a version number. Devices ignore older versions. All stop, and then correct to the same picture.

**One friend's connection stops.** Should all wait? A rule for the product: wait up to 5 seconds, then go on without them, and they jump later.

**The echo.** Each microphone hears the film from the speakers. The app knows the sound that it plays and can subtract it (echo cancellation), which works better with headphones. And make the film quieter while somebody speaks.

**How exact must it be?** The voices are 150 ms late anyway. So a difference of 100 to 200 ms between the films is hidden by the call itself. More effort brings nothing.
</details>

## Recap

- The allowed delay decides. 200 ms: UDP, a server that only forwards, no caches. Seconds: files, HTTP and a CDN.
- Phones sit behind routers. STUN tells them their outside address, hole punching opens the door, TURN is the relay when it fails, ICE tries all of it.
- Mesh costs upload, an MCU costs processors and delay, an SFU costs server bandwidth. SFU plus simulcast wins for groups.
- A receiver gets only what is on the screen and fits the connection. Voice has priority.
- Late is lost: the jitter buffer trades delay against gaps.
- End-to-end encryption works with an SFU, because it reads only the envelope. Recording and transcripts in the cloud end there.
- A live stream is transcoded once and copied a million times. Low-latency HLS publishes parts of segments, lets requests wait, and collapses them in the CDN.
- Replay and clips are only other lists of the same pieces.

## Go deeper

- [Calling Relay Infrastructure at WhatsApp scale (@Scale, 2024)](https://atscaleconference.com/calling-relay-infrastructure-at-whatsapp-scale/) — the best public description of a very large relay network: failover, subscriptions, New Year's Eve.
- [Ingesting Live Video Streams at Global Scale (Twitch, 2022)](https://blog.twitch.tv/en/2022/04/26/ingesting-live-video-streams-at-global-scale) — how streams find a data centre with free transcoders.
- [WebRTC for the Curious](https://webrtcforthecurious.com/) — a free book about ICE, media and congestion control, written by people who build it.
- [HTTP Live Streaming, second edition (draft)](https://datatracker.ietf.org/doc/draft-pantos-hls-rfc8216bis/) — the exact rules for parts, blocking requests and hints.
- [RFC 9605: Secure Frame (SFrame)](https://www.rfc-editor.org/rfc/rfc9605.html) — end-to-end encryption that an SFU can forward.
- [WhatsApp Encryption Overview (white paper)](https://www.whatsapp.com/security/WhatsApp-Security-Whitepaper.pdf) — the section "Group Calling" is one page long and very clear.

**Next:** [case study 17 — Maps and navigation: Google Maps](17_maps_and_navigation.md).
