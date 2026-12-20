import { expect, test } from '@playwright/test';

test('owner creates a meeting type and a guest can view it in the catalog', async ({ page }) => {
  await page.goto('/booking');
  await expect(page.getByRole('heading', { name: 'Каталог пока пуст' })).toBeVisible();
  await expect(page.getByText('Владелец календаря ещё не добавил типы встреч.')).toBeVisible();

  await page.goto('/owner');
  await expect(
    page.getByText('Типов встреч пока нет. Создайте первый, чтобы он появился в каталоге гостя.'),
  ).toBeVisible();
  await expect(page.getByText('Предстоящих встреч пока нет.')).toBeVisible();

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
  const calendar = page.getByRole('region', { name: 'Календарь доступности' });
  await expect(calendar).toBeVisible();
  await expect(calendar.getByText('Пн', { exact: true })).toBeVisible();
  await expect(calendar.getByText('Вс', { exact: true })).toBeVisible();
  await expect(page.getByRole('region', { name: 'Выбор времени' })).toContainText(
    'Выберите дату',
  );

  const firstAvailableDate = page
    .getByRole('button', { name: /доступно [1-9]\d* слотов/ })
    .first();
  await expect(firstAvailableDate).toBeEnabled();
  await firstAvailableDate.click();

  await page.getByRole('button', { name: '09:00', exact: true }).click();
  await expect(page.getByRole('status')).toContainText('09:00');
  await expect(page.getByRole('status')).toContainText('Europe/Moscow');

  await page.getByLabel('Ваше имя').fill('Алексей Гость');
  await page.getByLabel('Email').fill('guest@example.test');
  await page.getByRole('button', { name: 'Подтвердить встречу' }).click();
  await expect(page.getByRole('heading', { name: 'Встреча подтверждена' })).toBeVisible();
  await expect(page.getByText(/Вы записаны на .* в 09:00/)).toBeVisible();

  await page.goto('/owner');
  const upcomingMeetings = page.getByRole('list', { name: 'Предстоящие встречи' });
  await expect(upcomingMeetings.getByText('Знакомство')).toBeVisible();
  await expect(upcomingMeetings.getByText('Алексей Гость')).toBeVisible();
  await expect(upcomingMeetings.getByText('guest@example.test')).toBeVisible();
  await expect(upcomingMeetings.getByText(/в 09:00 \(МСК\)/)).toBeVisible();
});

test('owner deletes a meeting type without removing its upcoming booking', async ({ page }) => {
  await page.goto('/owner');
  await page.getByLabel('Название').fill('Тип для удаления');
  await page.getByLabel('Описание').fill('Проверить сохранение уже созданной встречи.');
  await page.getByLabel('Длительность (минуты)').fill('30');
  await page.getByRole('button', { name: 'Создать тип встречи' }).click();
  await expect(page.getByRole('heading', { name: 'Тип для удаления' })).toBeVisible();

  await page.goto('/booking');
  await page.getByRole('button', { name: 'Выбрать время для Тип для удаления' }).click();
  const firstAvailableDate = page
    .getByRole('button', { name: /доступно [1-9]\d* слотов/ })
    .first();
  await firstAvailableDate.click();
  const firstAvailableTime = page.getByRole('button', { name: /^\d{2}:\d{2}$/ }).first();
  const selectedTime = (await firstAvailableTime.innerText()).trim();
  await firstAvailableTime.click();
  await page.getByLabel('Ваше имя').fill('Гость после удаления');
  await page.getByLabel('Email').fill('deleted-type-guest@example.test');
  await page.getByRole('button', { name: 'Подтвердить встречу' }).click();
  await expect(page.getByRole('heading', { name: 'Встреча подтверждена' })).toBeVisible();

  await page.goto('/owner');
  const meetingType = page
    .getByRole('list', { name: 'Созданные типы встреч' })
    .getByRole('listitem')
    .filter({ has: page.getByRole('heading', { name: 'Тип для удаления' }) });
  await meetingType.getByRole('button', { name: 'Удалить тип встречи' }).click();
  await expect(meetingType).toHaveCount(0);

  await page.goto('/booking');
  await expect(page.getByRole('heading', { name: 'Тип для удаления' })).toHaveCount(0);
  await expect(page.getByRole('button', { name: /Тип для удаления/ })).toHaveCount(0);

  await page.goto('/owner');
  const upcomingMeetings = page.getByRole('list', { name: 'Предстоящие встречи' });
  await expect(upcomingMeetings.getByText('Тип для удаления')).toBeVisible();
  await expect(upcomingMeetings.getByText('Гость после удаления')).toBeVisible();
  await expect(upcomingMeetings.getByText('deleted-type-guest@example.test')).toBeVisible();
  await expect(upcomingMeetings.getByText(`в ${selectedTime} (МСК)`)).toBeVisible();
});

test('guest sees a useful conflict message when their selected slot is taken', async ({
  page,
}) => {
  await page.goto('/owner');
  await page.getByLabel('Название').fill('Проверка конфликта');
  await page.getByLabel('Описание').fill('Проверить обновление занятых слотов.');
  await page.getByLabel('Длительность (минуты)').fill('30');
  await page.getByRole('button', { name: 'Создать тип встречи' }).click();
  await expect(page.getByRole('heading', { name: 'Проверка конфликта' })).toBeVisible();

  await page.goto('/booking');
  await page.getByRole('button', { name: 'Выбрать время для Проверка конфликта' }).click();
  const firstAvailableDate = page
    .getByRole('button', { name: /доступно [1-9]\d* слотов/ })
    .first();
  await firstAvailableDate.click();
  const selectedSlot = page.getByRole('button', { name: /^\d{2}:\d{2}$/ }).first();
  const selectedTime = (await selectedSlot.innerText()).trim();
  await selectedSlot.click();
  await page.getByLabel('Ваше имя').fill('Гость');
  await page.getByLabel('Email').fill('guest@example.test');

  await page.route('**/api/bookings', async (route) => {
    const requestBody = route.request().postData() ?? '';
    await page.request
      .post('http://127.0.0.1:3300/api/bookings', {
        data: requestBody,
        headers: { 'Content-Type': 'application/json' },
      })
      .then((response) => expect(response.status()).toBe(201));
    await route.continue();
  });
  await page.getByRole('button', { name: 'Подтвердить встречу' }).click();

  await expect(page.getByRole('alert')).toContainText(
    'Это время только что заняли. Доступность обновлена — выберите другой слот.',
  );
  await expect(page.getByRole('button', { name: selectedTime, exact: true })).toHaveCount(0);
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
