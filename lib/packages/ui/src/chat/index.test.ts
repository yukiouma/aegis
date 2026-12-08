import { describe, expect, it } from 'vitest';

import { ChatBox, ChatComposer, ChatMessage, ChatMessageList } from './index';

describe('@aegis/ui/chat', () => {
  it('re-exports the chat primitives', () => {
    expect(ChatBox).toBeDefined();
    expect(ChatComposer).toBeDefined();
    expect(ChatMessage).toBeDefined();
    expect(ChatMessageList).toBeDefined();
  });
});
