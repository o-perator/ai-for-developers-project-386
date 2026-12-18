import { expect, test } from '@playwright/test';

test('owner creates a meeting type and a guest can view it in the catalog', async ({ page }) => {
  await page.goto('/booking');
  await expect(page.getByRole('heading', { name: 'Каталог пока пуст' })).toBeVisible();
  await expect(page.getByText('Владелец календаря ещё не добавил типы встреч.')).toBeVisible();

  await page.goto('/owner');
  await expect(
    page.getByText('Типов встреч пока нет. Создайте первый, чтобы он появился в каталоге гостя.'),
  ).toBeVisible();

  await page.getByLabel('Название').fill('Знакомство');
  await page.getByLabel('Описание').fill('Коротко познакомиться и обсудить запрос.');
  await page.getByLabel('Длительность (минуты)').fill('30');
  await page.getByRole('button', { name: 'Создать тип встречи' }).click();

  await expect(page.getByRole('heading', { name: 'Знакомство' })).toBeVisible();
  await expect(page.getByText('Коротко познакомиться и обсудить запрос.')).toBeVisible();
  await expect(page.getByText('30 мин.', { exact: true })).toBeVisible();

  await page.getByRole('link', { name: 'Запись' }).click();
  await expect(page.getByRole('heading', { name: 'Знакомство' })).toBeVisible();
  await expect(page.getByText('Коротко познакомиться и обсудить запрос.')).toBeVisible();
  await expect(page.getByText('30 МИНУТ')).toBeVisible();

  await page.getByRole('button', { name: 'Выбрать время для Знакомство' }).click();
  await expect(page.getByRole('heading', { name: 'Выберите дату и время' })).toBeVisible();

  const firstAvailableDate = page
    .getByRole('button', { name: /доступно [1-9]\d* слотов/ })
    .first();
  await expect(firstAvailableDate).toBeEnabled();
  await firstAvailableDate.click();

  await page.getByRole('button', { name: '09:00', exact: true }).click();
  await expect(page.getByRole('status')).toContainText('09:00');
  await expect(page.getByRole('status')).toContainText('Europe/Moscow');
});

test('guest sees an empty state when a meeting is longer than the workday', async ({ page }) => {
  await page.goto('/owner');
  await page.getByLabel('Название').fill('Слишком длинная встреча');
  await page.getByLabel('Описание').fill('Встреча для проверки отсутствия времени.');
  await page.getByLabel('Длительность (минуты)').fill('541');
  await page.getByRole('button', { name: 'Создать тип встречи' }).click();
  await expect(page.getByRole('heading', { name: 'Слишком длинная встреча' })).toBeVisible();

  await page.goto('/booking');
  await page
    .getByRole('button', { name: 'Выбрать время для Слишком длинная встреча' })
    .click();

  await expect(page.getByRole('heading', { name: 'Нет доступных слотов' })).toBeVisible();
  await expect(
    page.getByText('В ближайшие 14 дней нет времени, которое подходит для этой встречи.'),
  ).toBeVisible();
});
