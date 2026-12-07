#include "ft_list.h"
#include <stdio.h>
#include <stdlib.h>
__attribute__((unused)) static t_list *mk(void *d, t_list *n){ t_list *p = malloc(sizeof(*p)); p->data = d; p->next = n; return p; }
__attribute__((unused)) static void fr(t_list *h){ while (h) { t_list *n = h->next; free(h); h = n; } }

void ft_list_foreach(t_list *begin, void (*f)(void *));
static void show(void *p){ printf("%s", (char *)p); }
int main(void){
    ft_list_foreach(0, show);
    printf("E\n");
    t_list *h = mk("a", 0);
    ft_list_foreach(h, show);
    printf("\n");
    fr(h);
    h = mk("x", mk("y", mk("z", 0)));
    ft_list_foreach(h, show);
    printf("\n");
    fr(h);
    return 0;
}
