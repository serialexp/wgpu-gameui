import { Pager } from "@aeolun/forge-solid";
import { createSignal } from "solid-js";
import { Row } from "../../storyKit.tsx";

export const claims = ["layout/Pager"];

export default function PagerStory() {
  const [page, setPage] = createSignal(412);
  const [few, setFew] = createSignal(3);
  return (
    <>
      <Row caption="800 pages · fixed width wherever the page is">
        <Pager page={page()} count={800} onChange={setPage} />
      </Row>
      <Row caption="five pages · every page shown">
        <Pager page={few()} count={5} onChange={setFew} />
      </Row>
    </>
  );
}
