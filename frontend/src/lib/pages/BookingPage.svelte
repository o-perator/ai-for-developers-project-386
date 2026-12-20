<script lang="ts">
  import { onMount } from 'svelte';
  import { bookingsApi, meetingTypesApi } from '$lib/api/client';
  import { ResponseError, type AvailabilityResponse, type MeetingType } from '$lib/api/generated/src';
  import { dateKey } from '$lib/date-key';
  import { Button } from '$lib/components/ui/button';
  import {
    Card,
    CardDescription,
    CardHeader,
    CardTitle,
  } from '$lib/components/ui/card';

  let meetingTypes = $state<MeetingType[]>([]);
  let isLoading = $state(true);
  let errorMessage = $state('');
  let availability = $state<AvailabilityResponse | null>(null);
  let isLoadingAvailability = $state(false);
  let availabilityError = $state('');
  let selectedMeetingTypeId = $state('');
  let selectedDate = $state('');
  let selectedTime = $state('');
  let guestName = $state('');
  let guestEmail = $state('');
  let isSubmittingBooking = $state(false);
  let bookingError = $state('');
  let bookingConfirmed = $state(false);

  const weekdays = ['Пн', 'Вт', 'Ср', 'Чт', 'Пт', 'Сб', 'Вс'];
  const selectedDay = $derived(
    availability?.days.find((day) => dateKey(day.date) === selectedDate),
  );
  const hasAvailableTimes = $derived(
    availability?.days.some((day) => day.availableTimes.length > 0) ?? false,
  );
  const calendarCells = $derived.by(() => {
    if (!availability?.days.length) return [];

    const firstWeekday = availability.days[0].date.getUTCDay();
    const leadingEmptyDays = (firstWeekday + 6) % 7;
    return [...Array.from({ length: leadingEmptyDays }, () => null), ...availability.days];
  });

  onMount(() => {
    void loadMeetingTypes();
  });

  async function loadMeetingTypes() {
    try {
      meetingTypes = await meetingTypesApi.meetingTypesList();
    } catch {
      errorMessage = 'Не удалось загрузить каталог. Попробуйте обновить страницу.';
    } finally {
      isLoading = false;
    }
  }

  async function selectMeetingType(meetingType: MeetingType) {
    selectedMeetingTypeId = meetingType.id;
    selectedDate = '';
    selectedTime = '';
    bookingError = '';
    bookingConfirmed = false;
    availability = null;
    availabilityError = '';
    isLoadingAvailability = true;

    try {
      const result = await meetingTypesApi.meetingTypesAvailability({
        meetingTypeId: meetingType.id,
      });
      if (selectedMeetingTypeId === meetingType.id) {
        availability = result;
      }
    } catch {
      if (selectedMeetingTypeId === meetingType.id) {
        availabilityError = 'Не удалось загрузить доступное время. Попробуйте ещё раз.';
      }
    } finally {
      if (selectedMeetingTypeId === meetingType.id) {
        isLoadingAvailability = false;
      }
    }
  }

  async function submitBooking(event: SubmitEvent) {
    event.preventDefault();
    if (!selectedMeetingTypeId || !selectedDate || !selectedTime) return;

    bookingError = '';
    isSubmittingBooking = true;
    try {
      await bookingsApi.bookingsCreate({
        createBookingRequest: {
          meetingTypeId: selectedMeetingTypeId,
          date: new Date(`${selectedDate}T00:00:00.000Z`),
          startTime: selectedTime,
          guestName,
          guestEmail,
        },
      });
      bookingConfirmed = true;
    } catch (error) {
      if (error instanceof ResponseError && error.response.status === 409) {
        bookingError = 'Это время только что заняли. Доступность обновлена — выберите другой слот.';
        await refreshAvailability();
        selectedTime = '';
      } else {
        bookingError = 'Не удалось создать встречу. Проверьте данные и попробуйте ещё раз.';
      }
    } finally {
      isSubmittingBooking = false;
    }
  }

  async function refreshAvailability() {
    try {
      availability = await meetingTypesApi.meetingTypesAvailability({
        meetingTypeId: selectedMeetingTypeId,
      });
      availabilityError = '';
    } catch {
      availabilityError = 'Не удалось обновить доступное время. Попробуйте ещё раз.';
    }
  }

  function formatDate(date: string) {
    return new Intl.DateTimeFormat('ru-RU', {
      weekday: 'long',
      day: 'numeric',
      month: 'long',
      timeZone: 'Europe/Moscow',
    }).format(new Date(`${date}T12:00:00Z`));
  }

</script>

<section class="booking-page">
  <div class="intro">
    <p class="eyebrow">КАТАЛОГ ДЛЯ ГОСТЕЙ</p>
    <h1>Выберите время встречи.</h1>
    <p class="intro-copy">Сначала выберите тип встречи, затем дату и время по Москве.</p>
  </div>

  {#if isLoading}
    <p class="empty-state" role="status">Загружаем каталог встреч…</p>
  {:else if errorMessage}
    <p class="form-error" role="alert">{errorMessage}</p>
  {:else if meetingTypes.length === 0}
    <Card class="catalog-empty">
      <CardHeader>
        <CardTitle>Каталог пока пуст</CardTitle>
        <CardDescription>
          Владелец календаря ещё не добавил типы встреч. Загляните позже.
        </CardDescription>
      </CardHeader>
    </Card>
  {:else}
    <div class="meeting-type-catalog" aria-label="Каталог типов встреч">
      {#each meetingTypes as meetingType (meetingType.id)}
        <Card>
          <CardHeader>
            <p class="card-eyebrow">{meetingType.durationMinutes} МИНУТ</p>
            <CardTitle>{meetingType.name}</CardTitle>
            <CardDescription>{meetingType.description}</CardDescription>
            <Button
              aria-label={`Выбрать время для ${meetingType.name}`}
              aria-pressed={selectedMeetingTypeId === meetingType.id}
              onclick={() => void selectMeetingType(meetingType)}
            >
              Выбрать время
            </Button>
          </CardHeader>
        </Card>
      {/each}
    </div>
  {/if}

  {#if selectedMeetingTypeId}
    <section class="availability-panel" aria-live="polite">
      {#if isLoadingAvailability}
        <p class="empty-state" role="status">Загружаем доступное время…</p>
      {:else if availabilityError}
        <p class="form-error" role="alert">{availabilityError}</p>
      {:else if availability && !hasAvailableTimes}
        <Card class="availability-empty">
          <CardHeader>
            <CardTitle>Нет доступных слотов</CardTitle>
            <CardDescription>
              В ближайшие 14 дней нет времени, которое подходит для этой встречи.
            </CardDescription>
          </CardHeader>
        </Card>
      {:else if availability}
        <h2>Выберите дату и время</h2>
        <p class="availability-timezone">
          Время указано по часовому поясу владельца — {availability.timezone}.
        </p>

        <div class="availability-picker">
          <section class="calendar-card" aria-label="Календарь доступности">
            <div class="calendar-card-header">
              <div>
                <h3>Доступные даты</h3>
                <p>
                  {formatDate(dateKey(availability.days[0].date))} —
                  {formatDate(dateKey(availability.days[availability.days.length - 1].date))}
                </p>
              </div>
              <span class="calendar-timezone">14 дней · МСК</span>
            </div>

            <div class="calendar-weekdays" aria-hidden="true">
              {#each weekdays as weekday (weekday)}
                <span>{weekday}</span>
              {/each}
            </div>

            <div class="calendar-grid" role="group" aria-label="Календарь доступности">
              {#each calendarCells as day, index (day?.date ?? index)}
                {#if day}
                  <Button
                    class="calendar-day"
                    variant={selectedDate === dateKey(day.date) ? 'default' : 'outline'}
                    disabled={day.availableTimes.length === 0}
                    aria-pressed={selectedDate === dateKey(day.date)}
                    aria-label={`${formatDate(dateKey(day.date))}, доступно ${day.availableTimes.length} слотов`}
                    onclick={() => {
                      selectedDate = dateKey(day.date);
                      selectedTime = '';
                      bookingError = '';
                      bookingConfirmed = false;
                    }}
                  >
                    <span class="calendar-day-number">{day.date.getUTCDate()}</span>
                    <span class="calendar-day-slots" aria-hidden="true">
                      {day.availableTimes.length > 0 ? day.availableTimes.length : '—'}
                    </span>
                  </Button>
                {:else}
                  <span class="calendar-day-spacer" aria-hidden="true"></span>
                {/if}
              {/each}
            </div>
          </section>

          <section class="availability-time-card" aria-label="Выбор времени">
            {#if selectedDay}
              <h3>{formatDate(selectedDate)}</h3>
              <p>Выберите свободное время</p>
              {#if selectedDay.availableTimes.length > 0}
                <div class="availability-times" aria-label="Доступное время">
                  {#each selectedDay.availableTimes as time (time)}
                    <Button
                      variant={selectedTime === time ? 'default' : 'outline'}
                      aria-pressed={selectedTime === time}
                      onclick={() => {
                        selectedTime = time;
                        bookingError = '';
                        bookingConfirmed = false;
                      }}
                    >
                      {time}
                    </Button>
                  {/each}
                </div>
              {:else}
                <p class="empty-state">На эту дату свободного времени нет.</p>
              {/if}
            {:else}
              <h3>Выберите дату</h3>
              <p>Свободное время появится здесь после выбора дня в календаре.</p>
            {/if}
          </section>
        </div>

        {#if selectedDate && selectedTime}
          <section class="booking-details" aria-label="Данные для бронирования">
            <p class="availability-selection" role="status">
              Выбрано: {formatDate(selectedDate)} в {selectedTime} ({availability.timezone}).
            </p>

            {#if bookingConfirmed}
              <Card class="booking-confirmation">
                <CardHeader>
                  <CardTitle>Встреча подтверждена</CardTitle>
                  <CardDescription>
                    Вы записаны на {formatDate(selectedDate)} в {selectedTime} ({availability.timezone}).
                  </CardDescription>
                </CardHeader>
              </Card>
            {:else}
              <form class="booking-form" onsubmit={submitBooking}>
                <label>
                  Ваше имя
                  <input bind:value={guestName} name="guestName" autocomplete="name" required />
                </label>
                <label>
                  Email
                  <input
                    bind:value={guestEmail}
                    name="guestEmail"
                    type="email"
                    autocomplete="email"
                    required
                  />
                </label>
                <Button type="submit" disabled={isSubmittingBooking}>
                  {isSubmittingBooking ? 'Бронируем…' : 'Подтвердить встречу'}
                </Button>
              </form>
            {/if}
          </section>
        {/if}
      {/if}
      {#if bookingError}
        <p class="form-error" role="alert">{bookingError}</p>
      {/if}
    </section>
  {/if}
</section>
