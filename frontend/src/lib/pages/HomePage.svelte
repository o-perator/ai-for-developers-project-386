<script lang="ts">
  import { Button } from '$lib/components/ui/button';
  import {
    Card,
    CardContent,
    CardDescription,
    CardHeader,
    CardTitle,
  } from '$lib/components/ui/card';
  import { routes } from '$lib/routing';
</script>

<section class="home-layout">
  <div class="home-copy">
    <p class="eyebrow">КАЛЕНДАРЬ ВСТРЕЧ</p>
    <h1>Встречи, которые вписываются в ваш день.</h1>
    <p class="intro-copy">
      Здесь можно будет выбрать формат встречи и договориться о времени с владельцем календаря.
    </p>
    <Button class="home-cta" href={routes.booking} size="lg">
      Перейти к записи
    </Button>
    <p class="home-note">Онлайн-запись скоро появится.</p>
  </div>

  <Card class="home-preview-card">
    <CardHeader>
      <p class="card-eyebrow">ПРОСТО И ПОНЯТНО</p>
      <CardTitle>Как будет проходить запись</CardTitle>
      <CardDescription>
        В несколько шагов — от выбора встречи до подтверждения времени.
      </CardDescription>
    </CardHeader>
    <CardContent>
      <div class="step-list">
        <div class="step">
          <span class="step-number">01</span>
          <div>
            <strong>Выберите формат</strong>
            <p>У каждого типа встречи будет своя длительность.</p>
          </div>
        </div>
        <div class="step">
          <span class="step-number">02</span>
          <div>
            <strong>Найдите удобное время</strong>
            <p>Календарь покажет свободные варианты.</p>
          </div>
        </div>
        <div class="step">
          <span class="step-number">03</span>
          <div>
            <strong>Подтвердите встречу</strong>
            <p>Оставьте контакты, чтобы завершить запись.</p>
          </div>
        </div>
      </div>
    </CardContent>
  </Card>
</section>
