import { toast } from "../python";
import { classHashMap, initializeClassHashMap } from "./ClassHashMap";
import { getRootDocuments } from "./SteamTabElementsFinder";

export function unminifyElement(element: Element) {
  if (element.classList.length === 0) return;

  const classList = Array.from(element.classList);
  const unminifiedClassList = classList.map((c) => classHashMap.get(c) || c);
  element.setAttribute("unminified-class", unminifiedClassList.join(" "));
}

export function recursivelyUnminifyElement(element: Element) {
  unminifyElement(element);
  for (const child of element.children) recursivelyUnminifyElement(child);
}

const mutationObservers = new Map<Document, MutationObserver>();

function isElement(node: Node): node is Element {
  return node.nodeType === Node.ELEMENT_NODE;
}

export function mutationObserverCallback(mutations: MutationRecord[]) {
  mutations.forEach((mutation) => {
    if (mutation.type === "childList") {
      for (const node of mutation.addedNodes) {
        if (isElement(node)) recursivelyUnminifyElement(node);
      }
    } else if (mutation.attributeName === "class" && isElement(mutation.target)) {
      unminifyElement(mutation.target);
    }
  });
}

export function enableUnminifyMode(): boolean {
  const documents = getRootDocuments();
  for (const [doc, observer] of mutationObservers) {
    if (documents.has(doc)) continue;
    observer.disconnect();
    mutationObservers.delete(doc);
  }
  if (!documents.size) {
    toast("CSS Loader", "Could not enable Unminify Mode: no Steam UI root was found.");
    return false;
  }
  if (!mutationObservers.size) {
    void initializeClassHashMap().then(() => {
      for (const doc of mutationObservers.keys()) {
        for (const element of doc.getElementsByTagName("*")) unminifyElement(element);
      }
    });
  }
  for (const doc of documents) {
    if (mutationObservers.has(doc)) continue;
    for (const element of doc.getElementsByTagName("*")) unminifyElement(element);
    const observer = new MutationObserver(mutationObserverCallback);
    observer.observe(doc.documentElement, {
      attributeFilter: ["class"],
      childList: true,
      subtree: true,
    });
    mutationObservers.set(doc, observer);
  }
  return true;
}

export function disableUnminifyMode() {
  for (const observer of mutationObservers.values()) observer.disconnect();
  mutationObservers.clear();
}
