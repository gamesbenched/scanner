type Child = Node | string;

/** Creates an element. Text is never read as HTML, because hardware names come from the PC. */
export function el<K extends keyof HTMLElementTagNameMap>(
    tag: K,
    properties: Partial<HTMLElementTagNameMap[K]> = {},
    ...children: Child[]
): HTMLElementTagNameMap[K] {
    const element = Object.assign(document.createElement(tag), properties);
    element.append(...children);

    return element;
}

/**
 * Creates a button. It ignores the second click of a double-click, because that could land on the
 * button of the next screen and send a scan nobody has read yet.
 */
export function button(label: string, onClick: () => void, className = 'primary'): HTMLButtonElement {
    const onclick = (event: MouseEvent) => {
        if (event.detail < 2) {
            onClick();
        }
    };

    return el('button', { type: 'button', className, onclick }, label);
}
