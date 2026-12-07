#include "ft_list.h"
#include <stdio.h>
#include <stdlib.h>
__attribute__((unused)) static t_list *mk(void *d, t_list *n){ t_list *p = malloc(sizeof(*p)); p->data = d; p->next = n; return p; }
__attribute__((unused)) static void fr(t_list *h){ while (h) { t_list *n = h->next; free(h); h = n; } }

void ft_list_sort(t_list **begin, int (*cmp)());
static int cmp(void *a, void *b){ return ((char *)a)[0] - ((char *)b)[0]; }
int main(void){
    t_list *h = 0;
    ft_list_sort(&h, cmp);
    printf("%d\n", h == 0);
    h = mk("q", 0);
    t_list *head = h;
    ft_list_sort(&h, cmp);
    printf("%d %s\n", head == h, (char *)h->data);
    fr(h);
    h = mk("b", mk("b", mk("a", 0)));
    head = h;
    ft_list_sort(&h, cmp);
    printf("%d %s %s %s\n", head == h, (char *)h->data, (char *)h->next->data, (char *)h->next->next->data);
    fr(h);
    h = mk("a", mk("b", mk("c", 0)));
    ft_list_sort(&h, cmp);
    printf("%s %s %s\n", (char *)h->data, (char *)h->next->data, (char *)h->next->next->data);
    fr(h);
    return 0;
}
