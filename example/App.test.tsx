import { expect, open, test } from 'nsh/test';

test('customizes the avatar in 3D and 2D modes', async () => {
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

  // Switch to 2D flat mode and verify silhouette mapping + selection
  await app.press('2D 平面');
  expect(app.texts()).toContain('etavatar:v3:cloud:sky');
  await app.press('幽灵');
  expect(app.texts()).toContain('etavatar:v3:ghost:sky');

  // Switch back to 3D mode (ghost now has a dedicated 3D preset)
  await app.press('3D 立体');
  expect(app.texts()).toContain('etavatar:v2:ghost:sky');
  await app.press('菱形');
  expect(app.texts()).toContain('etavatar:v2:diamond:sky');
});
