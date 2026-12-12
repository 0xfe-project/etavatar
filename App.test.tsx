import { expect, open, test } from 'nsh/test';

test('customizes avatar shape, color, and session state', async () => {
  const app = await open('./App.tsx');
  expect(app.texts()).toContain('etavatar:v1:claude:coral');
  await app.press('云朵');
  expect(app.texts()).toContain('etavatar:v1:cloud:coral');
  await app.press('晴空蓝');
  expect(app.texts()).toContain('etavatar:v1:cloud:sky');
  await app.press('工具调用');
  expect(app.texts()).toContain('工具调用');
});
