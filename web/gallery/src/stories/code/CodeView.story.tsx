import { CodeView } from "@aeolun/forge-solid";
import { Row } from "../../storyKit.tsx";

export const claims = ["code/CodeView"];

const RUST = `    pub fn step(&mut self, dt: f32) {
        // Integrate velocities, then positions.
        for body in self.bodies.iter_mut() {
            body.vel += self.gravity * dt;
            body.pos += body.vel * dt;
        }
        let n = self.contacts.len();
        self.solve(n, "tgs", 4)?;
    }`;

const LUA = `-- spawn a crate where the player looks
local hit = raycast(player.eye, player.look, 30)
if hit then
  spawn("crate", hit.x, hit.y + 0.5)
end
--[[ long comment
     over two lines ]]
return { ok = true, count = #items }`;

const DIFF = `{
  "name": "voxel",
  "version": "0.4.0",
  "version": "0.5.0",
  "private": true
}`;

// A 20 000-line listing: only the chunks near the view are tokenized and laid out.
const BIG = (() => {
  const out: string[] = [];
  for (let i = 0; i < 20000; i++) {
    out.push(i % 7 === 0 ? `// section ${i / 7}` : `let v${i} = mix(a${i % 13}, ${i}.0, 0.5); // step ${i}`);
  }
  return out.join("\n");
})();

export default function CodeViewStory() {
  return (
    <>
      <Row caption="rust excerpt from line 120 · error mark · current line" align="start">
        <div style={{ width: "460px" }}>
          <CodeView code={RUST} language="rust" start={120} marks={{ 127: "error" }} current={123} />
        </div>
      </Row>
      <Row caption="lua at body size · json diff marks" align="start">
        <div style={{ width: "420px" }}>
          <CodeView code={LUA} language="lua" size="body" marks={{ 2: "warning", 4: "info" }} />
        </div>
        <div style={{ width: "260px" }}>
          <CodeView code={DIFF} language="json" marks={{ 3: "removed", 4: "added" }} />
        </div>
      </Row>
      <Row caption="soft wrap, no numbers · 20 000 lines in a 240px box" align="start">
        <div style={{ width: "260px" }}>
          <CodeView code={RUST} language="rust" wrap numbers={false} />
        </div>
        <div style={{ width: "460px" }}>
          <CodeView code={BIG} language="wgsl" maxHeight={240} />
        </div>
      </Row>
    </>
  );
}
