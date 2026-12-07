#include "ft_list.h"
#include <stdio.h>
#include <stdlib.h>
__attribute__((unused)) static t_list *mk(void *d, t_list *n){ t_list *p = malloc(sizeof(*p)); p->data = d; p->next = n; return p; }
__attribute__((unused)) static void fr(t_list *h){ while (h) { t_list *n = h->next; free(h); h = n; } }

void ft_list_reverse_fun(t_list *begin);
int main(void){
    ft_list_reverse_fun(0);
    printf("E\n");
    t_list *h = mk("a", 0);
    t_list *head = h;
    ft_list_reverse_fun(h);
    printf("%d %s %d\n", head == h, (char *)h->data, h->next == 0);
    fr(h);
    h = mk("a", mk("b", 0));
    head = h;
    ft_list_reverse_fun(h);
    printf("%d %s %s\n", head == h, (char *)h->data, (char *)h->next->data);
    fr(h);
    h = mk("a", mk("b", mk("c", mk("d", 0))));
    head = h;
    ft_list_reverse_fun(h);
    printf("%d %s %s %s %s\n", head == h, (char *)h->data, (char *)h->next->data, (char *)h->next->next->data, (char *)h->next->next->next->data);
    fr(h);
    return 0;
}
