import { expect, open, test } from 'nsh/test';

test('customizes the avatar shape, color, lifecycle state, and face', async () => {
  const app = await open('./App.tsx');
  expect(app.texts()).toContain('etavatar:v3:claude:coral');
  await app.press('云朵');
  expect(app.texts()).toContain('etavatar:v3:cloud:coral');
  await app.press('晴空蓝');
  expect(app.texts()).toContain('etavatar:v3:cloud:sky');
  await app.press('思考');
  expect(app.texts()).toContain('思考');
  await app.press('开心');
  expect(app.texts()).toContain('开心');
});
