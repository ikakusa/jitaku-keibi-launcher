import { Icon } from '@iconify/css-react';
import { createElement } from 'react';
import './mv-0fn.css';

const viewBox = { "width": 32, "height": 32 };

function Component(props) {
    return createElement(Icon, {
        ...props,
        "width": "2em",
        "height": "2em",
        viewBox,
        "content": `<path class="mv-0fn"/>`,
        "fallback": "carbon:light-filled"
    });
}

export default Component;