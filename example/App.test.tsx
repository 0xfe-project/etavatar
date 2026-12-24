import { Avatars } from 'etavatar';
import { expect, open, test } from 'nsh/test';
import { COLORS, PRESETS } from './src/avatar/presets.js';
import { SHAPES } from './src/avatar/shapes.js';
import { LIFECYCLE_LABELS, STUDIO_LIFECYCLE_STATES } from './src/avatar/states.js';

test('customizes the avatar in 3D and 2D modes', async () => {
  const app = await open('./App.tsx');
  expect(app.texts()).toContain('etavatar:v2:sunee:coral');
  await app.press('云朵');
  expect(app.texts()).toContain('etavatar:v2:cloudee:coral');
  await app.press('晴空蓝');
  expect(app.texts()).toContain('etavatar:v2:cloudee:sky');
  await app.press('开心');
  expect(app.texts()).toContain('开心');

  // Switch to 2D flat mode and verify silhouette mapping + selection
  await app.press('2D 平面');
  expect(app.texts()).toContain('etavatar:v3:cloud:sky');
  await app.press('幽灵');
  expect(app.texts()).toContain('etavatar:v3:ghost:sky');

  // A character stays itself from one mode to the other
  await app.press('大狗');
  expect(app.texts()).toContain('etavatar:v3:dog:sky');
  await app.press('3D 立体');
  expect(app.texts()).toContain('etavatar:v2:dog:sky');
  await app.press('2D 平面');
  expect(app.texts()).toContain('etavatar:v3:dog:sky');
  await app.press('幽灵');

  // Switch back to 3D mode (ghost now has a dedicated 3D preset)
  await app.press('3D 立体');
  expect(app.texts()).toContain('etavatar:v2:ghost:sky');
  await app.press('菱形');
  expect(app.texts()).toContain('etavatar:v2:diamond:sky');
});

test('acts out the same states in 3D and 2D', async () => {
  const app = await open('./App.tsx');
  for (const mode of ['3D 立体', '2D 平面']) {
    await app.press(mode);
    for (const { label } of STUDIO_LIFECYCLE_STATES) expect(app.texts()).toContain(label);
    await app.press('思考');
    expect(app.texts().filter((text) => text.includes('Spinner'))).toEqual([]);
  }
});

test('shows how much of the job is done', async () => {
  const app = await open('./App.tsx');
  expect(app.texts()).not.toContain('75%');
  await app.press('进度');
  await app.press('75%');
  expect(app.texts()).toContain('进度');
  await app.press('待机');
  expect(app.texts()).not.toContain('75%');
});

test('offers every silhouette, colour and state the native module has', async () => {
  expect(SHAPES.map((s) => s.id)).toEqual(Avatars.shapes());
  expect([...PRESETS].map((p) => p.id).sort()).toEqual(Avatars.presets().sort());
  expect(COLORS.map(({ id, hex }) => ({ id, hex }))).toEqual(Avatars.colors());
  expect(Avatars.states().filter((id) => !(id in LIFECYCLE_LABELS))).toEqual([]);
});
