import { Form, Head } from '@inertiajs/react';

import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';

interface Props {
  name: string;
  email: string;
}

export default function Dashboard({ name, email }: Props) {
  return (
    <>
      <Head title="Dashboard" />

      <div className="flex min-h-screen items-center justify-center bg-muted px-6">
        <Card className="w-full max-w-sm">
          <CardHeader>
            <CardTitle>Hello, {name}</CardTitle>
            <CardDescription>This page is only visible when you're logged in.</CardDescription>
          </CardHeader>

          <CardContent className="flex flex-col gap-6">
            <p className="text-sm text-muted-foreground">Signed in as {email}</p>

            <Form action="/logout" method="post">
              {({ processing }) => (
                <Button type="submit" variant="outline" disabled={processing} className="w-full">
                  Log out
                </Button>
              )}
            </Form>
          </CardContent>
        </Card>
      </div>
    </>
  );
}
