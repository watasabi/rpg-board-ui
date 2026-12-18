/** Attachment: mantém a lista no fim quando chega item novo, sem puxar quem rolou para cima para ler. */
export function stickToBottom(node: HTMLElement): () => void {
  let stuck = true;
  const toEnd = (): void => {
    if (stuck) node.scrollTop = node.scrollHeight;
  };
  const onScroll = (): void => {
    stuck = node.scrollHeight - node.scrollTop - node.clientHeight < 8;
  };
  const observer = new MutationObserver(toEnd);
  observer.observe(node, { childList: true, subtree: true });
  node.addEventListener('scroll', onScroll);
  toEnd();
  return () => {
    observer.disconnect();
    node.removeEventListener('scroll', onScroll);
  };
}
