import { Button } from "../design/button.tsx";
import { Page, useFinder } from "./frame/index.tsx";
import { LOOKS } from "./looks.ts";
import { useGoing } from "./using.tsx";

/** An address that leads nowhere, such as one with a wrong letter. */
export function Nothing() {
  const find = useFinder();
  const today = useGoing().link("/today");
  return (
    <Page look={LOOKS.found} title="There is nothing here">
      <div className="told">
      <p className="soft">Perhaps the address has a wrong letter, or the page has another one now.</p>
      <p className="acts">
        <Button kind="main" onClick={() => find()}>
          Find a page
        </Button>
        <a className="button line" href={today.href} onClick={today.onOpen}>
          Go to Today
        </a>
      </p>
      </div>
    </Page>
  );
}
