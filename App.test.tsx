import { expect, open, test } from 'nsh/test';

test('customizes 3D avatar preset, color, lifecycle state, and face', async () => {
  const app = await open('./App.tsx');
  expect(app.texts()).toContain('etavatar:v2:sunee:coral');
  await app.press('云朵');
  expect(app.texts()).toContain('etavatar:v2:cloudee:coral');
  await app.press('晴空蓝');
  expect(app.texts()).toContain('etavatar:v2:cloudee:sky');
  await app.press('思考');
  expect(app.texts()).toContain('思考');
  await app.press('开心');
  expect(app.texts()).toContain('开心');
});
