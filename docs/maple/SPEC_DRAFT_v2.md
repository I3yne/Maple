# Maple Language Syntax Specification (Draft v2)

เอกสารสรุปโครงสร้างและไวยากรณ์ของภาษา **Maple** (Luau-first ECS Compiler สำหรับ Roblox โดยใช้ `jecs` เป็น runtime พื้นฐาน)

**Draft v2 = Draft v1 ที่แก้ให้ตรงกับการตัดสินใจของเจ้าของโปรเจกต์ตั้งแต่คุยกันมา** โครงสร้างหัวข้อยังเหมือน v1 เพื่อเทียบง่าย รายการที่เปลี่ยนทั้งหมดอยู่ท้ายไฟล์ (ภาคผนวก A) ข้อความที่ติด `[spike]` มาจากผลทดลองของ Round 0 (ไม่ได้ตัดสินใจโดยเจ้าของ) ส่วน `[agent ตัดสินใจ]` คือเรื่องที่ปล่อยให้ agent เลือกและต้องบันทึกเหตุผลใน `DECISIONS.md`

ลำดับความสำคัญเมื่อขัดกัน: การตัดสินใจของเจ้าของ (`ROUND0_INPUTS.md`) > ข้อเท็จจริงจาก spike > เอกสารนี้ > อย่างอื่น

---

## 1. Language Foundation & Compilation Model

* **Base Language:** ใช้ไวยากรณ์และระบบ Type ของ **Luau** ทั้งหมดเป็นพื้นฐาน แล้วเสริมส่วนของ ECS และเครื่องมือฝั่ง Roblox เข้าไป

* **Source & Output:** ไฟล์ต้นฉบับใช้นามสกุล **`.mple`** ทั้งหมดจะถูก compile ออกมาเป็น `ModuleScript` ที่อ่านได้ (Readable Luau) โดยมีตัวรัน (entrypoint) เพียงตัวเดียวของแต่ละฝั่ง server/client

* **Zero-Overhead Rewrite:** `EntityId` เป็น primitive ของ `jecs` (ไม่ห่อเป็น handle object) คำสั่งสไตล์เมธอดอย่าง `e.set(...)` หรือ `e.add(...)` จะถูก compiler แปลงเป็น `World:set(e, ...)` ตรงๆ ตอน compile

* **Default World Rule:** คำสั่งใดก็ตามที่ไม่ได้ระบุ `in <World>` จะอ้างอิงไปยัง **default world** อัตโนมัติ **รวมถึงกรณีที่ compiler มองไม่ออกว่า `e` อยู่ world ไหน** (เช่น `e` เป็นพารามิเตอร์ของฟังก์ชัน) ให้ใช้ default world เสมอ ไม่ error

* **Inline & Block Attributes:** Attribute ทุกตัว (`@cached`, `@exclusive`, `@collection`, `@linked`, `@replicated`, `@remote`) รองรับการเขียนทั้งแบบบรรทัดเดียวและขึ้นบรรทัดใหม่ เช่น `@collection tag Enemy` หรือวางไว้เหนือบรรทัดประกาศ

* **กฎเครื่องหมาย `,` ใน `{ }` (ใช้กับ syntax ของ Maple เท่านั้น):** entity body, query body, component/struct/event body, `@world`, `@schedule` และอื่นๆ ที่เป็น syntax ของ Maple เอง
  * `{ ... }` ที่เขียน **บรรทัดเดียว** ต้องคั่นด้วย `,` เสมอ
  * `{ ... }` ที่ขึ้น **หลายบรรทัด** จะใส่หรือไม่ใส่ `,` ก็ได้ ทุกที่
  * table และ syntax ของ Luau ใช้กฎของ Luau ตามปกติ

* **บรรทัดต้องตรงกับต้นฉบับ (เหมือน Mint):** โค้ดที่เป็น logic ของผู้ใช้ (body ของฟังก์ชัน, `on` handler, query loop, hook, expression ต่างๆ) ต้องออกมาเป็น Luau ที่ **เลขบรรทัดตรงกับไฟล์ `.mple`** เพื่อให้ error และ debugger ชี้ถูกที่ **ข้อยกเว้น:** การประกาศ (`world`, `tag`, `component`, `struct`, `resource`, `relation`, `event`, `entity`) และไฟล์ registry ที่ compiler สร้าง ย้าย รวม หรือจัดรูปใหม่ได้ เพราะการ debug เกิดที่จุดที่เอาไปใช้ แต่การย้ายหรือขยายการประกาศ **ห้ามทำให้เลขบรรทัดของโค้ดผู้ใช้ที่อยู่ถัดมาเลื่อน** `[agent ตัดสินใจ]` วิธีทำ (เช่น เติมบรรทัดว่าง หรือเขียนในบรรทัดเดียวกัน) หลังศึกษาวิธีของ Mint

* **Packages:** รองรับเฉพาะ package ที่เป็น **Luau ธรรมดา** (Wally) ไม่มี library แบบ Maple ที่มีไฟล์ `.mple` ของตัวเองให้ติดตั้ง

* **ฝั่งของไฟล์ (server / client / shared):** ใช้ marker แบบ Mint คือ `@server`, `@client`, `@shared` ถ้าไม่ระบุอะไรเลย ถือว่าเป็น **`@shared`** (compile ไปทั้งสองฝั่ง) ฝั่งมีผลกับ phase บางตัวที่ใช้ได้เฉพาะบางฝั่ง (§6.2) และกับ service ที่มีเฉพาะฝั่งใดฝั่งหนึ่ง ตำแหน่งที่เขียน ระดับที่ใช้ (ทั้งไฟล์หรือละเอียดกว่านั้น) และ diagnostic ให้ตรวจดูว่า Mint ทำอย่างไรแล้วทำให้เหมือนที่สุดเท่าที่เข้ากับ Maple ได้ `[agent ตัดสินใจ]` ไฟล์ `@world` และ `@schedule` มีไฟล์เดียวต่อโปรเจกต์ ให้ agent ตัดสินใจว่าจัดการเรื่องฝั่งอย่างไร

---

## 2. ECS Core

### 2.1 World Declaration (`@world`)

บังคับให้มีไฟล์ World เพียง **1 ไฟล์** ต่อโปรเจกต์ ภายในไฟล์นี้ห้ามเขียน syntax อื่นใดนอกจากคำสั่งประกาศ `world`

```maple
@world -- บอก compiler ว่าไฟล์นี้เป็นไฟล์ world ห้ามมี syntax อื่น

world Main { default = true }
world Lobby
```

* สามารถประกาศได้หลาย world ในไฟล์เดียวกัน

* `default = true` ใช้กำหนด world หลัก หากไม่ได้ระบุไว้ compiler จะนับ world แรกเป็น default

* **Compilation Note:** compiler จะรวมไฟล์ `@world`, `component` และ `tag` ออกมาเป็นไฟล์ registry เดียวกันตอน compile เพื่อประกาศ tag IDs ก่อนสร้าง world ตาม best practice ของ `jecs` ให้ ID เสถียรและใช้ร่วมกันได้ทุก world (ลำดับที่สร้าง component ในแต่ละ world ต้องเหมือนกัน `[spike Q8]`)

* **สถานะ:** การใช้หลาย world จริงยังเลื่อนไปทีหลัง (ดู §3) แต่ไวยากรณ์ประกาศ world เก็บไว้ตามนี้

### 2.2 Component, Tag & Resource (Singleton)

```maple
component Velocity {
	x: number,
	y: number,
	z: number,
}
component Position { x: number, y: number, z: number }
component Health: number

tag Hostile

resource GameClock {
	elapsed: number,
	paused: boolean,
}
```

* `component` และ `tag` นับเป็น component เหมือนกัน แต่ `tag` ไม่มีข้อมูลภายใน

* แนะนำให้รวม `component` และ `tag` ไว้ไฟล์เดียว แต่แม้จะแยกไว้หลายไฟล์ compiler ก็จะรวบรวมไปไว้ในไฟล์ registry เดียวกันตอน compile อยู่ดี

* `component` และ `resource` ทำหน้าที่เป็น **type** ได้เหมือนคีย์เวิร์ด `type` ใน Luau (ชื่อ component จึงชนกับชื่อ type/global อื่นไม่ได้)

* `resource` คือ Singleton Component ระดับ world **สร้างด้วย `resource(...)`** และอ่านผ่าน `get`:

```maple
Main.resource(GameClock, { elapsed = 0, paused = false })
local clock = Main.get(GameClock)
```

### 2.3 Entity Template (`struct`)

ใช้กำหนดโครงสร้าง (Archetype / Template) ของ entity โดย**อ้างอิงจาก `component` และ `tag` ที่มีอยู่แล้ว** เพื่อไม่ให้ประกาศโครงสร้างซ้ำซ้อน

```maple
struct Slime {
	Position
	Velocity
	Health
	Hostile
}
```

* เป็นแค่โครงสำหรับตรวจเช็กตอน compile / LSP (ไม่ต้องกำหนดค่า default และยังไม่ spawn) หากสร้าง entity ตาม struct แล้วใส่ component ไม่ครบหรือผิด type ตัว compiler/LSP จะแจ้งเตือน

* **การจับคู่ entity กับ struct ทำโดย "ชื่อ" เท่านั้น** ไม่ต้องเขียนชื่อ struct ในไวยากรณ์ของ `entity` (ไม่มี `entity slime: Slime`) เช่น `entity slime { ... }` จะถูกตรวจกับ `struct Slime` โดยเทียบชื่อโดยไม่สนตัวพิมพ์ใหญ่/เล็กของตัวอักษรแรก entity ที่ไม่มีชื่อ (`entity { ... }`) ไม่ถูกตรวจ และถ้าเขียน type annotation เอง (`local e: Slime = entity { ... }`) จะตรวจกับ struct นั้นด้วย `[agent ตัดสินใจ]`

* ทำหน้าที่เป็น **type** ได้เหมือนคีย์เวิร์ด `type` ใน Luau

* ไม่จำเป็นต้องแยกไฟล์ สามารถเขียนรวมในไฟล์ `.mple` ปกติได้เลย

### 2.4 Entity Creation & Destruction

คำสั่ง `entity` จะ **spawn ทันที** และคืนค่าเป็น `EntityId`

```maple
-- สร้างและ spawn ใน default world
entity slime {
	Position = { x = 2, y = 1, z = 8 }
	Health = 200
	Hostile
}

-- ระบุ world ที่ต้องการ
entity shopkeeper in Lobby {
	Position = { x = 0, y = 0, z = 0 }
}

-- สร้างให้อยู่หลาย world พร้อมกัน
entity jack in Lobby, Main {
	Health = 100
}

-- กฎการใช้เครื่องหมาย , (comma) ดู §1
entity goblin { Health = 100, Position = { x = 0, y = 0, z = 0 } } -- ผ่าน: บรรทัดเดียวต้องมี ,
-- entity barrel { Health = 50 Position = {} }                      -- ไม่ผ่าน: บรรทัดเดียวไม่มี ,
entity apple { -- หลายบรรทัดจะใส่หรือไม่ใส่ , ก็ได้ (snippet แนะนำให้ไม่ใส่เพราะ clean และเขียนเร็วกว่า)
	Health = 20
	Position = { x = 1, y = 2, z = 3 }
}

-- สร้างแบบ dynamic (spawn ทันที)
local bullet: EntityId = entity {
	Position = { x = 0, y = 2, z = 2 }
}
local npc = entity in Lobby {
	Health = 50
}

-- ลบ entity
Main.despawn(bullet)
e.despawn() -- ถ้า compiler รู้ world ของ e จาก scope ใช้ world นั้น ถ้าไม่รู้ใช้ default world
```

### 2.5 Component Composition

```maple
local e = entity {}

-- ผ่านตัวแปร e (compiler แปลงเป็น World:set / :add / :remove ให้โดยไม่มี overhead)
e.set(Position, { x = 0, y = 1, z = 0 }) -- เพิ่มหรืออัปเดตข้อมูล component
e.add(Hostile)                            -- เพิ่ม tag
e.remove(Hostile)                         -- ลบ component หรือ tag
local pos = e.get(Position)               -- อ่านค่า (ไม่มีคืน nil)
local alive = e.has(Health)               -- เช็คว่ามี component/tag ไหม

-- ผ่านชื่อ world โดยตรง
Main.set(e, Position, { x = 0, y = 1, z = 0 })
Main.add(e, Hostile)
Main.remove(e, Hostile)
```

### 2.6 การเขียนค่า component ใน loop

```maple
for e, hp in query { Health } do
	hp -= 1 -- Health เป็น number (ไม่ใช่ table): compiler แปลงเป็น World:set(e, Health, hp - 1)
end

for e, pos, vel in query { Position, Velocity } do
	pos.x += vel.x * dt -- Position เป็น table: แก้ field ในที่เดิมได้ตรงๆ
end
```

* **component ที่ค่าเป็นตัวเลข/string/boolean (ไม่ใช่ table):** การกำหนดค่าให้ตัวแปรใน loop (`hp = ...`, `hp -= 1`) ถูกเขียนใหม่เป็น `set` ที่ world ที่ถูกต้องให้อัตโนมัติ หรือจะเขียน `e.set(Health, ...)` เองก็ได้ทั้งสองแบบ

* **component ที่ค่าเป็น table:** แก้ field ตรงๆ ได้ เพราะตัวแปรชี้ไปที่ค่าที่เก็บอยู่จริง `[spike Q2]`

* **ข้อควรระวังกับ `on change`:** การแก้ field ของ table โดยตรง **ไม่ทำให้ `on change` ทำงาน** มีเฉพาะ `set` เท่านั้นที่ทำให้ทำงาน `[spike Q5]` ถ้าต้องการให้ hook ทำงานให้เรียก `e.set(...)` compiler ควรเตือนเมื่อพบกรณีนี้ (ที่ตรวจได้) `[agent ตัดสินใจ]` รายละเอียดการเตือน

* **ลบ/แก้ entity ใน loop:** แก้หรือลบ component ของ entity ที่กำลังวนอยู่ได้ปลอดภัย การแก้ entity อื่นระหว่างวนไม่ปลอดภัย `[spike Q12]` ดูรายละเอียดและวิธีหลีกเลี่ยงในสเปกที่ agent เขียน

---

## 3. Multi-World & Cross-World Access

> **สถานะ: เลื่อนการทำ (deferred)** แนวคิดด้านล่างยังเป็นเป้าหมายการออกแบบ ไวยากรณ์ `in <World>` เก็บไว้ให้ใช้ได้ในอนาคตโดยไม่ต้องเปลี่ยนรูปแบบ แต่ Round 1 ทำเฉพาะ default world ตัวเดียว

Maple ออกแบบให้ใช้งานหลาย world และสื่อสารข้าม world ได้สะดวกโดย**ไม่มีการ sync อัตโนมัติข้าม world** เพื่อคุม performance และจังหวะการทำงานให้ชัดเจน

* **Static World Membership:** entity จะถูกกำหนดไว้ตั้งแต่ตอนสร้างว่าจะอยู่ world ไหนบ้าง (เช่น `entity jack in Lobby, Main { ... }`) ทำให้ compiler/LSP เตือนได้ทันทีหากมีการเข้าถึง world ที่ entity นั้นไม่ได้อยู่

* **ID Mapping:** แม้ `jecs` แต่ละ world จะออก `EntityId` แยกกัน (เช่น `world1` = `237`, `world2` = `341`) แต่ Maple จะมีตัวกลางแมพ ID ระหว่าง world ให้เฉพาะ entity ที่อยู่หลาย world (entity ที่อยู่ world เดียวไม่มี overhead)

* **Cross-World Access:** เรียกผ่านชื่อ world ปลายทางตรงๆ ได้เลย compiler จะดู world ต้นทางของ `e` แล้วแทรกตัวแปลง ID ให้เอง

```maple
for e, pos in Main query { Position } do
	-- e มาจาก Main แต่สั่งแก้/อ่านข้อมูลของ entity เดียวกันใน Lobby ได้ทันที
	Lobby.set(e, Health, 100)
	Lobby.add(e, Ready)
	local hp = Lobby.get(e, Health)
end

-- อ่าน resource ข้าม world
local lobbyClock = Lobby.get(GameClock)
```

---

## 4. Query System

### 4.1 Query Declaration & Iteration

```maple
-- ประกาศแบบมีชื่อ
query movable {
	Position -- ใส่แค่ชื่อ component/tag ไม่ต้องระบุ type ซ้ำ
	Velocity
}

-- เก็บลงตัวแปร local
local movableQuery = query { Position, Velocity }

-- เขียนแบบ inline ใน loop (ไม่ต้องพิมพ์ .iter() เองตาม jecs เวอร์ชันใหม่)
for e, pos, vel in query { Position, Velocity } do
	pos.x += vel.x * dt
end

-- ระบุ world ที่ต้องการ query
for e, burn in Lobby query { Burning, !Dead } do
	burn.duration -= dt
	if burn.duration <= 0 then
		e.remove(Burning)
		-- หรือ Lobby.remove(e, Burning)
	end
end
```

### 4.2 Query Expressions

รองรับทั้งรูปแบบสัญลักษณ์ (เขียนสั้นและเร็ว รองรับคีย์บอร์ด 60%) และคีย์เวิร์ด (อ่านง่ายชัดเจน) เพื่อรองรับความถนัดที่ต่างกัน

| ความหมาย | สัญลักษณ์ | คีย์เวิร์ดทางเลือก | ตัวอย่าง |
| :--- | :--- | :--- | :--- |
| **Required** (ต้องมีและอ่าน/เขียนได้) | *(ไม่มี)* | — | `Position` |
| **Read-Only** (อ่านอย่างเดียว) | `-` | `read`, `const` | `-Velocity`, `read Velocity`, `const Velocity` |
| **Without / Exclude** (ต้องไม่มี) | `!` | `without` | `!Dead`, `without Dead` |
| **With** (ต้องมี — ใช้กรอง) | *(ไม่มี)*, `&` | `with` | `Enemy`, `&Enemy`, `with Enemy` |
| **Optional** (มีหรือไม่มีก็ได้) | `?`, `+` | — | `?Shield`, `+Shield` |

```maple
query combat {
	Position
	-Velocity      -- หรือ read Velocity / const Velocity
	!Dead          -- หรือ without Dead
	&Enemy         -- หรือ Enemy / with Enemy
	+Shield        -- หรือ ?Shield
}
```

* **กฎการอ่าน term:** ภายใน query body **ไม่มี operator สองฝั่ง** (binary) เครื่องหมาย `- ! & ? +` เป็น prefix ของ term เท่านั้น term ใหม่เริ่มได้ที่ต้นบรรทัด ดังนั้น `Position` ขึ้นบรรทัดใหม่ตามด้วย `-Velocity` คือสอง term ไม่ใช่ `Position - Velocity` และบรรทัดเดียวต้องคั่นด้วย `,` ตามกฎใน §1

* **สิ่งที่ jecs ไม่มีในตัว `[spike Q4]`:** ไม่มี optional และไม่มี read-only ใน query ของ jecs ดังนั้น read-only เป็นการตรวจตอน compile เท่านั้น (ไม่ให้เขียนค่ากลับ) ส่วน optional ให้ compiler สร้างโค้ดอ่านค่า component นั้นแยก (อาจเป็น `nil`)

> **หมายเหตุ:** ตัด change detection (`#Position`) และ Any-Of (`A | B`) ออกเพื่อให้ map ลง `jecs` ได้ตรงๆ โดยไม่มี runtime overhead

### 4.3 Query Caching

ใช้ `@cached` เพื่อให้ compiler แปลงไปเรียก `:cached()` ของ `jecs`

```maple
@cached query movable {
	Position
	Velocity
}

local movableQuery = @cached query { Position, Velocity }
```

---

## 5. Relationships

อ้างอิงระบบ Pair ของ `jecs` (`jecs.pair(Relation, Target)` และ `jecs.Wildcard`) โดยใช้รูปแบบการเรียกฟังก์ชัน `Relation(target)`

```maple
-- ประกาศ relation (ทั้งแบบไม่มีข้อมูล, แบบ exclusive และแบบมีข้อมูล)
relation ChildOf
@exclusive relation Targeting -- 1 entity เล็งได้ทีละเป้าหมายเดียว (แทนที่ของเดิมอัตโนมัติ)
relation DealsDamage: number

-- ใช้งานตอนสร้าง entity หรือเพิ่ม/ลบภายหลัง
entity sword {
	ChildOf(player)
	DealsDamage(slime) = 25
}

e.add(Targeting(boss))
e.remove(Targeting(boss))

-- ใช้งานใน query (ใช้ _ แทน wildcard)
for e, target in query { Targeting(_) } do
	-- target คือ EntityId ของเป้าหมาย
end

for e, pos in query { ChildOf(player), Position } do
	-- entity ที่เป็นลูกของ player และมี Position
end
```

* การลบ entity ที่เป็นเป้าหมายของ relation ใช้พฤติกรรมเริ่มต้นของ jecs (บางกรณีลบ entity ที่ชี้มาด้วย) `[spike Q6, Q7]` ยังไม่มี attribute ให้เลือก cleanup ในรอบแรก

---

## 6. System & Scheduling

### 6.1 Systems & Phase Hooks

เขียน logic ด้วยฟังก์ชัน Luau ปกติ แล้วผูกเข้ากับ phase หรือ built-in lifecycle hooks ผ่านคำสั่ง `on`

```maple
local function movementSystem(dt: number)
	for e, pos, vel in query { Position, Velocity } do
		pos.x += vel.x * dt
		pos.y += vel.y * dt
	end
end

-- Custom phases (ตั้งชื่อเองทั้งหมด และต้องประกาศในไฟล์ @schedule)
on Update(dt: number)
	movementSystem(dt)
end

on Input(dt: number)
end

-- Built-in startup hooks ของ Maple (มีเฉพาะชุดนี้)
on PreStartup() end
on Startup() end
on PostStartup() end
on Ready() end
```

* **phase ไม่มีชื่อ built-in:** `Input`, `Update` และชื่ออื่นในตัวอย่างเป็นแค่ตัวอย่าง ผู้ใช้ตั้งชื่อเองทั้งหมดและ **ต้องประกาศใน `@schedule`** ทุกตัว `on <Phase>` ที่ไม่ได้ประกาศเป็น compile error ชื่อที่ Maple มีให้เองมีแค่ startup hooks สี่ตัวข้างบน

* **ลำดับใน phase เดียวกัน ภาษาไม่รับประกัน** ทั้งในไฟล์เดียวกันและต่างไฟล์ ถ้าต้องการลำดับ ให้แตก phase ใหม่แล้วจัดลำดับ phase ใน `@schedule` การ implement ควรทำให้ผลเหมือนเดิมทุกครั้งที่รัน (เพื่อ debug ซ้ำได้) แต่ผู้ใช้ห้ามพึ่งลำดับนั้น

### 6.2 Scheduling (`@schedule`)

บังคับให้มีไฟล์ Schedule เพียง **1 ไฟล์** ต่อโปรเจกต์ ห้ามมี syntax อื่นปน

```maple
@schedule -- บอก compiler ว่าไฟล์นี้เป็นไฟล์ schedule ห้ามมี syntax อื่น

-- schedule <ชื่อ Event ของ RunService> { รายชื่อ phase เรียงลำดับจากบนลงล่าง }
schedule Heartbeat {
	Input
	PreUpdate
	Update
	PostUpdate
	FixedUpdate { dt = 1/60 } -- fixed timestep
	Cleanup
}

schedule RenderStepped {
	Camera
	UI
}

-- จัดลำดับการรันระดับไฟล์สำหรับ startup hooks (เรียงจากบนลงล่าง)
PreStartup {
	file_name
	file2_name
}
```

* ชื่อ phase ตั้งได้อย่างอิสระ หากต้องการจัดลำดับการทำงานของ system หลายตัวในเฟรมเดียวกัน สามารถแตก phase เพิ่มได้ทันที (เช่น `PreUpdate`, `Update`, `PostUpdate`)

* **ครอบคลุมทุก event ของ RunService ที่ใช้ได้จริง** ไม่ใช่แค่ `Heartbeat` กับ `RenderStepped` ในตัวอย่าง รายชื่อ event ที่ใช้ได้ ฝั่งที่ใช้ได้ และ argument ของแต่ละตัว ให้ยึดตามตารางที่ได้จากเอกสาร Roblox และ Mint ใน Round 0 (`ROUND0_SPIKE.md` Q15) ถ้า phase ผูกกับ event ที่ไม่มีในฝั่งของไฟล์นั้น เป็น compile error event ที่ใช้ไม่ได้ (เชื่อมต่อไม่ได้ หรือเป็น security ภายใน) เป็น compile error ส่วน `Rollback` ใช้ได้พร้อม warning ว่าไม่เคยเห็นมันทำงาน

* **home schedule:** `schedule` ตัวแรกในไฟล์เป็น home schedule ใช้กำหนดจังหวะหมุน buffer ของ event (§7.3)

* **Enable / Disable Phase:** เปิดหรือปิดการทำงานทั้ง phase ได้ตอน runtime

```maple
enable Input
disable Input
```

---

## 7. Lifecycle, Observability, Events & Signals

### 7.1 Component, Entity & Phase Hooks

```maple
-- Component hooks
on add Health(e, hp)
	print(e, hp)
end

on remove Health(e)
end

on change Health(e, old, new)
end

-- Entity lifecycle hooks
on construct Entity(e)
end

on destroy Entity(e)
end

-- Phase state hooks
on enable Input()
end

on disable Input()
end
```

* component เดียวกันมี `on add` / `on change` / `on remove` ได้หลายตัว (compile ไปใช้ signal แบบหลาย listener ของ jecs `[spike Q5]`)

* `on change` ทำงานเมื่อมีการ `set` เท่านั้น ไม่ทำงานเมื่อแก้ field ใน table โดยตรง (§2.6)

* **`on change` และค่าเก่า:** hook ของ jecs ส่งเฉพาะค่าใหม่ ไม่มีค่าเก่า `[spike Q5]` พารามิเตอร์ `old` ในตัวอย่างจึงทำไม่ได้ตรงๆ ให้ agent เลือกว่าจะตัด `old` ออก หรือให้ Maple เก็บค่าเก่าเองถ้าคุ้มกับต้นทุน แล้วบันทึกเหตุผลกับทางเลือกที่ไม่ได้เลือก `[agent ตัดสินใจ]`

* `on construct Entity` / `on destroy Entity` ครอบคลุมอะไรได้บ้างขึ้นกับสิ่งที่ jecs มี (เช่น entity ที่สร้างผ่านคำสั่งของ Maple) ให้เขียนขอบเขตไว้ชัดเจน `[agent ตัดสินใจ]`

* hook ทำงานในระหว่างการแก้ world จึงไม่ควรแก้โครงสร้าง (เพิ่ม/ลบ entity) ใน hook ตรงๆ `[spike Q5]`

### 7.2 Observe (Query Enter / Leave)

ดักจังหวะที่ entity เริ่มเข้าเงื่อนไขครบตาม query (`enter`) หรือหลุดออกจากเงื่อนไข (`leave`) jecs ไม่มีให้ในตัว Maple runtime สร้างให้ `[spike Q9]`

```maple
observe enter { Health, Poisoned, !Dead }(e, hp, poison)
	-- รันครั้งเดียวเมื่อ entity ตรงตามเงื่อนไขครบ
end

observe leave { Health, Poisoned, !Dead }(e)
	-- รันเมื่อเงื่อนไขใดเงื่อนไขหนึ่งหายไป
end
```

### 7.3 Events (Buffered ตามจังหวะของ home schedule & ข้าม World)

ใช้สื่อสารระหว่าง system ภายในเฟรมหรือข้าม world โดยเก็บลงคิว

```maple
event DamageDealt {
	attacker: EntityId,
	target: EntityId,
	amount: number,
}

-- ส่ง event เข้า default world หรือระบุ world
emit DamageDealt { attacker = a, target = b, amount = 25 }
Lobby.emit(DamageDealt { attacker = a, target = b, amount = 25 })

-- อ่าน event ใน system ตาม phase ที่ต้องการ
on Update(dt)
	for ev in events DamageDealt do
		-- ประมวลผล ev.attacker, ev.target, ev.amount
	end
end
```

* **การเก็บ event:** event แต่ละชนิดเก็บแบบ **double buffer** ที่หมุนเมื่อจบ **home schedule** (§6.2) และ **จุดอ่านแต่ละจุด** (`for ev in events X`) มี **cursor ของตัวเอง** ทำให้ทุกจุดอ่านเห็น event แต่ละตัวครั้งเดียวพอดี แม้ schedule ของจุดอ่านจะทำงานด้วยจังหวะต่างจาก home schedule ข้อแลกเปลี่ยน: โค้ดที่ปล่อยออกมามีตัวแปร cursor เพิ่มต่อจุดอ่าน และ event อยู่ได้นานสูงสุดสอง tick ของ home schedule

* `emit ... to / except` ใช้ได้เฉพาะกับ `@remote event` (§8.5) event ธรรมดาไม่มีผู้รับเฉพาะกลุ่ม

### 7.4 Signals (Immediate)

ยืมระบบ `signal` จาก **Mint** มาใช้โดยตรง สำหรับเคสที่ต้องการยิงแจ้งเตือนและตอบสนองทันที (immediate callback)

---

## 8. Roblox Integration & Networking

### 8.1 Instance References (`@linked`)

ผูก lifecycle ระหว่าง entity กับ Roblox `Instance` (despawn entity -> เรียก `:Destroy()`, Instance ถูกทำลาย -> despawn entity)

```maple
@linked component Rig: Model
@linked component Part: BasePart
```

### 8.2 CollectionService Tags (`@collection`)

ผูก `tag` ของ Maple เข้ากับ `CollectionService` ของ Roblox อัตโนมัติตอน `Startup` (`GetInstanceAddedSignal` / `GetInstanceRemovedSignal`)

```maple
@collection tag KillBrick             -- ใช้ชื่อ tag ใน Roblox เป็น "KillBrick"
@collection("EnemyNPC") tag Enemy     -- กำหนดชื่อ tag ใน Studio เอง
```

* เมื่อ Instance ได้รับ tag: **ค้นก่อนว่ามี entity ของ Instance นั้นอยู่แล้วหรือยัง ถ้ายังไม่มีค่อยสร้าง entity ใหม่** แล้วใส่ tag ของ Maple ให้

* Instance เก็บอยู่ใน **component built-in ของ Maple** ชื่อ `InstanceRef` `[agent ตัดสินใจใน Round 0 (D010)]` (`Instance` ใช้ไม่ได้เพราะชนชื่อ type ของ Roblox)

### 8.3 Services & Packages

ใช้รูปแบบเดียวกับ **Mint** รองรับ package ที่เป็น Luau ธรรมดาผ่าน Wally เท่านั้น

```maple
service Players ReplicatedStorage

service {
	Players,
	ReplicatedStorage,
}
```

### 8.4 Component Replication & Runtime Network Filter

ควบคุมการ replicate component จาก Server ไป Client โดย**ค่าเริ่มต้นจะไม่ส่งให้ใครจนกว่าจะอนุญาตผ่าน `net.allow`** (ปลอดภัยกว่าและกันข้อมูลหลุดโดยไม่ตั้งใจ)

```maple
-- ประกาศระดับการ replicate
@replicated component SecretRole: string                                            -- default: ไม่ส่งใครจนกว่าจะอนุญาตผ่าน net.allow
@replicated(all) component Health: number                                           -- ส่งทุกคน
@replicated(all, unreliable) component Position { x: number, y: number, z: number } -- ส่งทุกคนผ่านช่องทาง unreliable
@replicated(owner) component Inventory { items: { string } }                        -- ส่งเฉพาะเจ้าของ

-- ควบคุมสิทธิ์การมองเห็นตอน runtime (รับได้ทั้ง Player เดี่ยว และ { Player })
net.allow(e, player)
net.allow(e, { player1, player2 })
net.allow(e, SecretRole, { player1, player2 }) -- ระบุเฉพาะ component

net.deny(e, player)
net.deny(e, { player1, player2 })
```

* **Snapshot & Cleanup อัตโนมัติ:** เมื่อผู้เล่นถูก `net.allow` ตัว runtime จะส่ง initial snapshot ของ component ที่ replicate ไปให้ทันที และเมื่อถูก `net.deny` จะส่งคำสั่ง despawn/hide ฝั่ง client เพื่อไม่ให้เกิด ghost entity

* **สถานะ:** ออกแบบอย่างเดียวใน Round 0 และ 0b ยังไม่มีโค้ด การเลือก transport ยังไม่ตัดสิน

### 8.5 Remote Events

ใช้ syntax เดียวกับ `event` ปกติ แต่กำกับทิศทางด้วย `@remote` และกรองผู้รับด้วยคีย์เวิร์ด `to` / `except`

```maple
@remote(client -> server) event AttackRequest { target: EntityId }
@remote(server -> client) event PlayVfx { pos: Vector3, kind: string }

-- ส่งจาก Server ไป Client (รองรับทั้ง Player เดี่ยว และ table/array ของ Player)
emit PlayVfx { pos = p, kind = "hit" }                        -- ส่งทุกคน
emit PlayVfx { pos = p, kind = "hit" } to player              -- ส่งเฉพาะคนเดียว
emit PlayVfx { pos = p, kind = "hit" } to { player1, player2 } -- ส่งเฉพาะกลุ่ม
emit PlayVfx { pos = p, kind = "hit" } except attacker        -- ส่งทุกคนยกเว้น attacker
```

* **Transport Agnostic:** ไวยากรณ์แยกขาดจาก transport layer ตอน codegen สามารถเลือกภายหลังได้ว่าจะส่งผ่าน Roblox `RemoteEvent`, `Blink`, `ByteNetMax` หรือ custom buffer

* **ความปลอดภัย:** `EntityId` ที่ client ส่งมา (เช่น `AttackRequest.target`) **ห้ามเชื่อ** โค้ดที่ compiler สร้างฝั่งรับต้องตรวจก่อนถึงโค้ดผู้ใช้ว่า entity นั้นยังมีอยู่จริง (ใช้การตรวจที่รู้ generation ของ id `[spike Q7]`) และในอนาคตตรวจว่าผู้ส่งมีสิทธิ์เห็น entity นั้น โดยใช้รายการตรวจความปลอดภัยที่ดัดแปลงจาก `REPLICATION.md` ของ Mint

---

## 9. สิ่งที่ยืมจาก Mint & หัวข้อที่ยังเปิดไว้ (TBD)

### ยืมจาก Mint มาต่อยอด

* **Toolchain & CLI:** โครงสร้างคำสั่ง CLI (`build`, `watch`, `check`, `init`, `doctor`, `map`, `explain`, `lints`, `packages sync`)

* **Type Checking & Diagnostics:** การส่ง Luau ไปเช็กผ่าน `luau-lsp` พร้อม source map ย้อนกลับไปไฟล์ `.mple`, ระบบ diagnostic code และ lints

* **Ecosystem:** การ map โปรเจกต์ Rojo/Wally, โครงสร้าง LSP / tree-sitter / Zed extension, และ test harness บน Lune

* **Language Features:** `service`, `signal` และแนวคิด typed remote (ไม่มี `package` แบบ Maple: ดู §1)

### หัวข้อที่ยังเปิดไว้ (รอสรุปในรอบถัดไป)

* การเลือก Transport Backend สำหรับ `@remote` และ `@replicated` (Roblox Native vs `Blink` vs `ByteNetMax` vs Custom Buffer)

* การเพิ่ม/ย้าย entity เข้า world ใหม่แบบ dynamic ระหว่าง runtime (นอกเหนือจากการประกาศตั้งแต่ตอนสร้าง)

* การคัดเลือกฟีเจอร์/lints ย่อยจาก Mint ว่าจะนำตัวไหนมาปรับใช้ใน Maple บ้าง

* การทำ multi-world จริง (§3)

* hook ตอน server ปิด: Mint มี phase `Shutdown` (ฝั่ง server, ผูกกับ `BindToClose`) ร่างนี้ยังไม่มี `[agent ตัดสินใจ]` ว่าควรเพิ่มหรือไม่ พร้อมเหตุผล

---

## ภาคผนวก A: สิ่งที่เปลี่ยนจาก v1

| # | เปลี่ยนอะไร | ที่มา | อยู่ในหัวข้อ |
|---|---|---|---|
| 1 | นามสกุลไฟล์ `.mp` → `.mple` | O-11 | §1, §2.3, §9 |
| 2 | จับคู่ entity กับ struct ด้วยชื่อ ไม่ต้องเขียนชื่อ struct ใน `entity` | O-01 | §2.3 |
| 3 | ไม่รู้ world ของ `e` → ใช้ default world เสมอ | O-02 | §1, §2.4 |
| 4 | `hp -= 1` กับ component ที่ไม่ใช่ table ถูกเขียนใหม่เป็น `set`; มี `e.set` ชัดๆ ได้ | O-03 | §2.6 (ใหม่) |
| 5 | กฎ `,` ใช้กับ syntax ของ Maple ทุกที่ (v1 ระบุแค่ entity); กฎอ่าน term ใน query | O-04 | §1, §4.2 |
| 6 | phase ตั้งเองและต้องประกาศใน `@schedule`; ไม่รับประกันลำดับใน phase เดียวกัน | O-05 | §6.1 |
| 7 | สร้าง resource ด้วย `Main.resource(...)` แทน `Main.add(...)` | O-06 | §2.2 |
| 8 | `@collection`: ค้นก่อนสร้าง; เก็บ Instance ใน component built-in | O-07 | §8.2 |
| 9 | event เป็น double buffer + cursor; `schedule` ครอบคลุมทุก event ของ RunService | O-08 | §6.2, §7.3 |
| 10 | รองรับเฉพาะ package Luau ธรรมดา | O-09 | §1, §8.3 |
| 11 | `EntityId` จาก client ห้ามเชื่อ | O-10 | §8.5 |
| 12 | บรรทัดของโค้ดผู้ใช้ต้องตรงกับต้นฉบับ; การประกาศเป็นข้อยกเว้น | O-12 | §1 |
| 13 | `to / except` เฉพาะ `@remote event` | O-14 b | §7.3, §8.5 |
| 14 | `Rollback` ใช้ได้พร้อม warning; event ที่ใช้ไม่ได้เป็น error | O-14 c | §6.2 |
| 15 | hook ซ้ำกันได้หลายตัวต่อ component | O-14 f | §7.1 |
| 16 | multi-world ระบุว่าเลื่อนการทำ | inputs §5 | §3 |
| 17 | เพิ่ม `e.get` / `e.has` | agent ใน Round 0 ใช้อยู่แล้ว; เจ้าของยังไม่ได้ยืนยัน | §2.5 |
| 18 | แยกชัดว่าอะไรมาจาก spike และอะไรให้ agent ตัดสินใจ | — | ทั้งไฟล์ |
| 19 | ฝั่งของไฟล์: `@server` / `@client` / `@shared`, ไม่ระบุ = shared | O-16 | §1 |
| 20 | ค่าเก่าของ `on change` ไม่มีใน jecs; เพิ่มข้อสังเกตเรื่อง `Shutdown` | spike Q5, Q15a | §7.1, §9 |

ข้อ 17 และข้อความที่ติด `[spike]` ตรวจกับ `ROUND0_SPIKE.md` อีกครั้งใน Round 0b ถ้าผลจริงไม่ตรง ให้ผลจริงชนะและแก้ไฟล์นี้เป็น v3 พร้อมบันทึกเหตุผล
