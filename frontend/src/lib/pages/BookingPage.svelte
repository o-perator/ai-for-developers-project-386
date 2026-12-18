<script lang="ts">
  import { onMount } from 'svelte';
  import { meetingTypesApi } from '$lib/api/client';
  import type { MeetingType } from '$lib/api/generated/src';
  import {
    Card,
    CardDescription,
    CardHeader,
    CardTitle,
  } from '$lib/components/ui/card';

  let meetingTypes = $state<MeetingType[]>([]);
  let isLoading = $state(true);
  let errorMessage = $state('');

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
</script>

<section class="booking-page">
  <div class="intro">
    <p class="eyebrow">КАТАЛОГ ДЛЯ ГОСТЕЙ</p>
    <h1>Выберите тип встречи.</h1>
    <p class="intro-copy">Посмотрите описание и длительность каждого формата.</p>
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
          </CardHeader>
        </Card>
      {/each}
    </div>
  {/if}
</section>
