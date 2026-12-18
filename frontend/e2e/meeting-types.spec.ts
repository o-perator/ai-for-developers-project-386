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
});
