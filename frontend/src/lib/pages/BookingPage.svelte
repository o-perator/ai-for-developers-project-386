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

<section class="placeholder-page">
  <Card class="placeholder-card">
    <CardHeader>
      <p class="card-eyebrow">ЗАПИСЬ НА ВСТРЕЧУ</p>
      <CardTitle>Запись скоро появится</CardTitle>
      <CardDescription>
        Мы готовим возможность выбрать тип встречи и удобное время. Пока записаться нельзя.
      </CardDescription>
    </CardHeader>
    <CardContent>
      <p class="placeholder-note" role="note">
        Это заглушка: создание записей ещё не реализовано.
      </p>
      <Button href={routes.home} variant="outline">Вернуться на главную</Button>
    </CardContent>
  </Card>
</section>
